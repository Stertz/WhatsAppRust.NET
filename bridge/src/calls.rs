//! One voice or video call at a time, carried between WhatsApp and the browser of the user over a WebSocket.
//!
//! The call lasts as long as the socket: closing it hangs up. Text messages are JSON, commands one way and what
//! happens in the call the other. Binary messages are media, and their first byte says which: sound is 60 ms of
//! 16 kHz mono samples (little-endian, 16 bits); a picture is an H.264 access unit (Annex B) after a header with
//! whether a decoder can start on it, the quarter turns that put it upright, a spare byte and its 90 kHz time.

use std::sync::{Arc, OnceLock};
use std::time::Duration;

use axum::extract::ws::{Message, WebSocket};
use futures_util::stream::{SplitSink, SplitStream};
use futures_util::{SinkExt, StreamExt};
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::time::Instant;
use whatsapp_rust::voip::direct::{self, DirectAudio};
use whatsapp_rust::voip::{
    CallEvent, CallHandle, CallLinkMedia, KeyframeUrgency, TimedVideoFrame, VIDEO_UPGRADE_TIMEOUT, VideoFrame,
    VideoSource, VideoState, VideoUpgradeToken,
};
use whatsapp_rust::wacore::time;
use whatsapp_rust::wacore::types::call::{CallAction, IncomingCall};
use whatsapp_rust::{CallError, Jid};

use crate::events;
use crate::feed::Signal;
use crate::session::Session;

const SOUND: u8 = 1;
const PICTURE: u8 = 2;
const PICTURE_HEADER: usize = 8;
/// What the library takes at a time: 60 ms.
const SAMPLES: usize = 960;
/// A call nobody answers ends here, as on the phone.
const RINGS_FOR: Duration = Duration::from_secs(60);
/// A call answered here has this long to carry sound.
const CONNECTS_WITHIN: Duration = Duration::from_secs(30);
/// The browser sends sound all the time, even muted: this long without any means it is gone.
const HEARD_WITHIN: Duration = Duration::from_secs(10);
/// Sound waiting for a slow browser: older than this is dropped, or the talk would lag behind more and more.
const SOUND_WAITING: usize = 5;
/// Pictures waiting for a slow browser: past this they are skipped up to the next one a decoder can start on.
const PICTURES_WAITING: usize = 15;

pub enum Plan {
    Call { to: Jid, video: bool },
    Answer { offer: Box<IncomingCall>, video: bool },
    CallLink { token_or_url: String, media: CallLinkMedia, video: bool },
    GroupCall { targets: Vec<Jid>, group_jid: Option<Jid>, video: bool },
    GroupBoundCall { group_jid: Jid, video: bool },
    VoiceChat { group_jid: Jid, targets: Option<Vec<Jid>> },
    JoinVoiceChat { call_id: String, call_creator: Jid, group_jid: Option<Jid> },
}

/// What WhatsApp says about a call outside of its media.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Heard {
    Ringing,
    Ended(&'static str),
}

/// Reads a call signal; none when it does not change how the call shows.
pub fn heard(action: &CallAction) -> Option<Heard> {
    match action {
        CallAction::PreAccept { .. } => Some(Heard::Ringing),
        CallAction::Reject { reason, .. } => {
            Some(Heard::Ended(if reason.as_deref() == Some("busy") { "busy" } else { "declined" }))
        }
        CallAction::Terminate { reason, .. } => Some(Heard::Ended(match reason.as_deref() {
            Some("accepted_elsewhere" | "rejected_elsewhere") => "elsewhere",
            _ => "ended",
        })),
        _ => None,
    }
}

#[derive(Debug, PartialEq, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
enum Command {
    Mute { on: bool },
    Video { on: bool },
    Keyframe,
    Invite { jid: String },
    Ring { jid: String },
    Wave { jid: String },
    WaveAll,
    HangUp,
}

/// The pictures of the camera, each with the time it was taken.
struct Camera(async_channel::Receiver<TimedVideoFrame>);

impl VideoSource for Camera {
    fn frames(&self) -> async_channel::Receiver<Vec<u8>> {
        // Not used: the library prefers the pictures with their time.
        async_channel::bounded(1).1
    }

    fn timed_frames(&self) -> Option<async_channel::Receiver<TimedVideoFrame>> {
        Some(self.0.clone())
    }
}

fn sound(samples: &[i16]) -> Vec<u8> {
    let mut frame = Vec::with_capacity(1 + samples.len() * 2);
    frame.push(SOUND);
    frame.extend(samples.iter().flat_map(|x| x.to_le_bytes()));
    frame
}

fn picture(frame: &VideoFrame) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(PICTURE_HEADER + frame.data.len());
    bytes.extend([PICTURE, u8::from(frame.keyframe), frame.orientation & 3, 0]);
    bytes.extend(frame.timestamp.to_le_bytes());
    bytes.extend(&frame.data);
    bytes
}

/// Media from the browser; none when it is not in the shape the call takes.
enum Media {
    Sound(Vec<i16>),
    Picture { keyframe: bool, frame: TimedVideoFrame },
}

fn media(bytes: &[u8]) -> Option<Media> {
    match bytes.split_first()? {
        (&SOUND, samples) if samples.len() == SAMPLES * 2 => {
            Some(Media::Sound(samples.chunks_exact(2).map(|x| i16::from_le_bytes([x[0], x[1]])).collect()))
        }
        (&PICTURE, _) if bytes.len() > PICTURE_HEADER => Some(Media::Picture {
            keyframe: bytes[1] == 1,
            frame: TimedVideoFrame::builder()
                .data(bytes[PICTURE_HEADER..].to_vec())
                .timestamp(u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]))
                .orientation(bytes[2] & 3)
                .build(),
        }),
        _ => None,
    }
}

/// The ends of the call on this side: what the library reads from and writes to.
struct Ends {
    microphone: (async_channel::Sender<Vec<i16>>, async_channel::Receiver<Vec<i16>>),
    speaker: (async_channel::Sender<Vec<i16>>, async_channel::Receiver<Vec<i16>>),
    camera: (async_channel::Sender<TimedVideoFrame>, async_channel::Receiver<TimedVideoFrame>),
    screen: (async_channel::Sender<VideoFrame>, async_channel::Receiver<VideoFrame>),
}

impl Ends {
    fn new() -> Self {
        Self {
            microphone: async_channel::bounded(3),
            speaker: async_channel::bounded(16),
            camera: async_channel::bounded(8),
            screen: async_channel::bounded(60),
        }
    }

    fn camera(&self) -> Camera {
        Camera(self.camera.1.clone())
    }

    /// The oldest sound gives way: the library only reads once the call is up, and late sound is worthless.
    fn say(&self, samples: Vec<i16>) {
        if self.microphone.0.is_full() {
            let _ = self.microphone.1.try_recv();
        }
        let _ = self.microphone.0.try_send(samples);
    }
}

async fn start(session: &Session, plan: &Plan, ends: &Ends) -> Result<CallHandle, CallError> {
    let voip = session.client.voip();
    let (microphone, speaker) = (ends.microphone.1.clone(), ends.speaker.0.clone());
    match plan {
        Plan::Call { to, video } => {
            // A call goes to the private id of the person; WhatsApp tells it when it is not known yet.
            if !to.is_lid() && matches!(session.client.get_lid_pn_entry(to).await, Ok(None)) {
                let contacts = session.client.contacts();
                let asked = contacts.get_user_info(std::slice::from_ref(to));
                let _ = tokio::time::timeout(Duration::from_secs(5), asked).await;
            }
            let call = voip.call(to).audio(microphone, speaker);
            if *video { call.video(ends.camera(), ends.screen.0.clone()).start().await } else { call.start().await }
        }
        Plan::Answer { offer, video } => {
            let call = voip.accept(offer).audio(microphone, speaker);
            if *video { call.video(ends.camera(), ends.screen.0.clone()).start().await } else { call.start().await }
        }
        Plan::CallLink { token_or_url, media, video } => {
            let call = voip.call_link(token_or_url, *media).audio(microphone, speaker);
            if *video { call.video(ends.camera(), ends.screen.0.clone()).start().await } else { call.start().await }
        }
        Plan::GroupCall { targets, group_jid, video } => {
            let mut call = voip.group_call(targets);
            if let Some(group) = group_jid {
                call = call.group(group.clone());
            }
            let call = call.audio(microphone, speaker);
            if *video { call.video(ends.camera(), ends.screen.0.clone()).start().await } else { call.start().await }
        }
        Plan::GroupBoundCall { group_jid, video } => {
            let call = voip.group_call_by_id(group_jid).audio(microphone, speaker);
            if *video { call.video(ends.camera(), ends.screen.0.clone()).start().await } else { call.start().await }
        }
        Plan::VoiceChat { group_jid, targets } => {
            let audio = DirectAudio::Pcm { source: Arc::new(microphone), sink: Arc::new(speaker) };
            direct::voice_chat(session.client.clone(), group_jid, targets.as_deref(), audio).await
        }
        Plan::JoinVoiceChat { call_id, call_creator, group_jid } => {
            let audio = DirectAudio::Pcm { source: Arc::new(microphone), sink: Arc::new(speaker) };
            direct::join_voice_chat(session.client.clone(), call_id, call_creator, group_jid.as_ref(), audio).await
        }
    }
}

/// Sends to the browser what happens in the call and its media, until the call drops `texts`.
async fn write(
    mut socket: SplitSink<WebSocket, Message>,
    texts: async_channel::Receiver<Value>,
    speaker: async_channel::Receiver<Vec<i16>>,
    screen: async_channel::Receiver<VideoFrame>,
    call: Arc<OnceLock<CallHandle>>,
) {
    let mut skipping = false;
    loop {
        let message = tokio::select! {
            biased;
            text = texts.recv() => match text {
                Ok(text) => Message::Text(text.to_string().into()),
                Err(_) => break,
            },
            Ok(samples) = speaker.recv() => {
                if speaker.len() > SOUND_WAITING {
                    continue;
                }
                Message::Binary(sound(&samples).into())
            }
            Ok(frame) = screen.recv() => {
                skipping = !frame.keyframe && (skipping || screen.len() > PICTURES_WAITING);
                if skipping {
                    if let Some(call) = call.get() {
                        call.request_peer_keyframe(KeyframeUrgency::Coalesced);
                    }
                    continue;
                }
                Message::Binary(picture(&frame).into())
            }
        };
        if !matches!(tokio::time::timeout(HEARD_WITHIN, socket.send(message)).await, Ok(Ok(()))) {
            return;
        }
    }
    let _ = socket.close().await;
}

/// What the browser says; none once it is gone.
async fn read(socket: &mut SplitStream<WebSocket>) -> Option<Message> {
    match socket.next().await {
        Some(Ok(Message::Close(_))) => None,
        Some(Ok(message)) => Some(message),
        _ => None,
    }
}

fn command(text: &str) -> Option<Command> {
    serde_json::from_str(text).ok()
}

/// How the camera goes on: it depends on what each side already shows.
#[derive(Debug, PartialEq)]
enum Way {
    /// The other side asked for video.
    Accept,
    /// The call has video, only not ours.
    Resume,
    /// A voice call: the other side is asked.
    Ask,
    /// Ours is on or asked for.
    Nothing,
}

/// Ours comes first in `states`, as the library keeps them.
fn way(requested: bool, states: Option<(VideoState, VideoState)>) -> Way {
    match states {
        _ if requested => Way::Accept,
        Some((ours, _)) if !ours.is_inactive_for_call_mode() => Way::Nothing,
        Some((ours, theirs)) if ours == VideoState::Stopped || !theirs.is_inactive_for_call_mode() => Way::Resume,
        _ => Way::Ask,
    }
}

/// What a word of the other side about video means to the browser, given whether it still owes us an answer.
fn shown(state: VideoState, requested: bool, asked: bool) -> &'static str {
    match state {
        _ if requested => "asking",
        // Only its camera went off: ours goes on, and what was asked still waits.
        VideoState::Stopped => "off",
        _ if !state.is_inactive_for_call_mode() => "on",
        _ if asked => "refused",
        // The library let go of our camera too.
        _ => "voice",
    }
}

/// The call while it is up, and its video on each side.
struct Live {
    handle: CallHandle,
    ends: Ends,
    texts: async_channel::Sender<Value>,
    /// When our request for video, not answered yet, is given up.
    asked: Option<Instant>,
    /// The other side asks for video.
    request: Option<VideoUpgradeToken>,
    /// A picture was lost on the way to the library: the next ones are useless until one a decoder can start on.
    skipping: bool,
}

impl Live {
    fn tell(&self, text: Value) {
        let _ = self.texts.try_send(text);
    }

    async fn obey(&mut self, command: Command) {
        let done = match command {
            Command::Mute { on } => self.handle.set_muted(on).await,
            Command::Video { on: true } => self.show().await,
            Command::Video { on: false } if self.filming() => {
                self.asked = None;
                self.handle.stop_video().await
            }
            Command::Keyframe => {
                self.handle.request_peer_keyframe(KeyframeUrgency::Coalesced);
                Ok(())
            }
            Command::Invite { jid } => match jid.parse::<Jid>() {
                Ok(target) => self.handle.invite_participant(&target).await,
                Err(_) => Err(CallError::Setup("invalid participant JID".into())),
            },
            Command::Ring { jid } => match jid.parse::<Jid>() {
                Ok(target) => self.handle.ring_participant(&target).await,
                Err(_) => Err(CallError::Setup("invalid participant JID".into())),
            },
            Command::Wave { jid } => match jid.parse::<Jid>() {
                Ok(target) => self.handle.wave_participant(&target).await,
                Err(_) => Err(CallError::Setup("invalid participant JID".into())),
            },
            Command::WaveAll => self.handle.wave_all().await,
            Command::Video { on: false } | Command::HangUp => Ok(()),
        };
        if let Err(error) = done {
            log::warn!("A change in the call failed: {error}");
        }
    }

    /// Our camera is on, or waits for the other side to take it.
    fn filming(&self) -> bool {
        self.handle.video_states().is_some_and(|(ours, _)| !ours.is_inactive_for_call_mode())
    }

    async fn show(&mut self) -> Result<(), CallError> {
        let (camera, screen) = (self.ends.camera(), self.ends.screen.0.clone());
        let request = self.request.take();
        let way = way(request.is_some(), self.handle.video_states());
        log::info!("The camera goes on: {way:?}, from {:?}.", self.handle.video_states());
        let shown = match (way, request) {
            (Way::Accept, Some(token)) => self.handle.accept_video(token, camera, screen).await,
            (Way::Resume, _) => self.handle.resume_video(camera, screen).await,
            (Way::Ask, _) => {
                // A little after the library gives up, so its answer comes first.
                self.asked = Some(Instant::now() + VIDEO_UPGRADE_TIMEOUT + Duration::from_millis(500));
                self.handle.start_video(camera, screen).await
            }
            _ => Ok(()),
        };
        if shown.is_err() {
            self.asked = None;
            self.tell(json!({ "type": "video", "state": "failed" }));
        }
        shown
    }

    /// The other side took too long: WhatsApp gives up by itself, without a word to us.
    fn give_up(&mut self) {
        self.asked = None;
        if !self.filming() {
            log::info!("The other side did not answer our video.");
            self.tell(json!({ "type": "video", "state": "unanswered" }));
            if self.handle.video_states().is_some_and(|(_, theirs)| !theirs.is_inactive_for_call_mode()) {
                self.tell(json!({ "type": "video", "state": "on" }));
            }
        }
    }

    /// The other side shows its camera in a voice call: its pictures need a place to go even with our camera off.
    async fn watch(&mut self) {
        if !matches!(self.handle.video_states(), Some((ours, theirs))
            if ours.is_inactive_for_call_mode() && ours != VideoState::Stopped && !theirs.is_inactive_for_call_mode())
        {
            return;
        }
        let watching = match self.handle.resume_video(self.ends.camera(), self.ends.screen.0.clone()).await {
            Ok(()) => self.handle.stop_video().await,
            failed => failed,
        };
        match watching {
            Ok(()) => self.handle.request_peer_keyframe(KeyframeUrgency::Immediate),
            Err(error) => log::warn!("The video of the other side does not show: {error}"),
        }
    }

    fn take(&mut self, bytes: &[u8]) {
        match media(bytes) {
            Some(Media::Sound(samples)) => self.ends.say(samples),
            Some(Media::Picture { keyframe, frame }) if self.filming() => {
                self.skipping &= !keyframe;
                if !self.skipping && self.ends.camera.0.try_send(frame).is_err() {
                    self.skipping = true;
                    self.tell(json!({ "type": "keyframe" }));
                }
            }
            _ => {}
        }
    }

    /// Follows what the media tells; says how the call ended when it did.
    async fn follow(&mut self, event: CallEvent) -> Option<&'static str> {
        match event {
            CallEvent::VideoKeyframeNeeded => self.tell(json!({ "type": "keyframe" })),
            CallEvent::PeerMuteChanged { muted, .. } => self.tell(json!({ "type": "muted", "on": muted })),
            CallEvent::PeerVideoStateChanged { state, upgrade_token, .. } => {
                // A request without a token met ours on the way and is already settled. Any other word ends the request.
                self.request = upgrade_token;
                let shows = shown(state, self.request.is_some(), self.asked.is_some());
                log::info!(
                    "The other side said {state:?} about video: {shows}, with {:?}.",
                    self.handle.video_states()
                );
                if matches!(shows, "on" | "refused") {
                    self.asked = None;
                }
                self.tell(json!({ "type": "video", "state": shows }));
                if shows == "on" {
                    self.watch().await;
                }
            }
            CallEvent::RelayAllocateFailed(_)
            | CallEvent::RelayAllocateTimedOut
            | CallEvent::RelayReconnectTimedOut
            | CallEvent::MediaSetupFailed(_) => {
                log::warn!("The media of the call failed: {event:?}");
                return Some("failed");
            }
            CallEvent::AudioSilent { .. } | CallEvent::AudioReceptionStalled { .. } => {
                log::warn!("The call has no sound: {event:?}");
            }
            _ => {}
        }
        None
    }
}

/// Carries the call from its start to its end. The caller holds the line of the session for as long as this runs.
pub async fn carry(session: Arc<Session>, socket: WebSocket, plan: Plan) {
    let (sink, mut browser) = socket.split();
    let (texts, waiting) = async_channel::unbounded();
    let ends = Ends::new();
    let known = Arc::new(OnceLock::new());
    let writer = tokio::spawn(write(sink, waiting, ends.speaker.1.clone(), ends.screen.1.clone(), known.clone()));
    let reason = talk(&session, &mut browser, plan, ends, texts.clone(), &known).await;
    let _ = texts.try_send(json!({ "type": "state", "state": "ended", "reason": reason }));
    drop(texts);
    let _ = tokio::time::timeout(Duration::from_secs(2), writer).await;
}

async fn talk(
    session: &Session,
    browser: &mut SplitStream<WebSocket>,
    plan: Plan,
    ends: Ends,
    texts: async_channel::Sender<Value>,
    known: &OnceLock<CallHandle>,
) -> &'static str {
    let mut signals = session.call_signals();
    // What the user does while the call starts waits for it; leaving does too, so the other side hears of it.
    let (mut waiting, mut left) = (Vec::new(), false);
    let started = {
        let starting = start(session, &plan, &ends);
        tokio::pin!(starting);
        loop {
            tokio::select! {
                started = &mut starting => break started,
                message = tokio::time::timeout(HEARD_WITHIN, read(browser)), if !left => match message.unwrap_or(None) {
                    Some(Message::Text(text)) => match command(&text) {
                        Some(Command::HangUp) => left = true,
                        Some(command) => waiting.push(command),
                        None => {}
                    },
                    Some(_) => {}
                    None => left = true,
                },
            }
        }
    };
    let handle = match started {
        Ok(handle) => handle,
        Err(error) => {
            log::warn!("The call did not start: {error}");
            return "failed";
        }
    };
    let _ = known.set(handle.clone());
    let id = handle.call_id().to_owned();
    let (mine, video, peer) = match &plan {
        Plan::Call { to, video } => (true, *video, Some(to.clone())),
        Plan::Answer { offer, video } => (false, *video, Some(offer.from.clone())),
        Plan::CallLink { video, .. } => (true, *video, None),
        Plan::GroupCall { targets, group_jid, video } => {
            (true, *video, group_jid.clone().or_else(|| targets.first().cloned()))
        }
        Plan::GroupBoundCall { group_jid, video } => (true, *video, Some(group_jid.clone())),
        Plan::VoiceChat { group_jid, .. } => (true, false, Some(group_jid.clone())),
        Plan::JoinVoiceChat { group_jid, call_creator, .. } => {
            (false, false, Some(group_jid.clone().unwrap_or_else(|| call_creator.clone())))
        }
    };
    let note = |kind: &'static str| {
        if let Some(peer) = &peer {
            session.feed.push(noted(kind, &id, peer, video));
        }
    };
    if mine {
        note("CallOffer");
    }
    let mut call = Live { handle, ends, texts, asked: None, request: None, skipping: false };
    let reason = if left {
        "hungUp"
    } else {
        call.tell(json!({ "type": "state", "state": if mine { "calling" } else { "connecting" }, "callId": id }));
        for command in waiting {
            call.obey(command).await;
        }
        let limit = Instant::now() + if mine { RINGS_FOR } else { CONNECTS_WITHIN };
        follow(&mut call, browser, &mut signals, &id, limit, mine, || note("CallAccept")).await
    };
    // Tells the other side when it does not know yet; a call that already ended is left alone.
    call.handle.terminate().await;
    note("CallTerminate");
    reason
}

async fn follow(
    call: &mut Live,
    browser: &mut SplitStream<WebSocket>,
    signals: &mut tokio::sync::broadcast::Receiver<(String, Heard)>,
    id: &str,
    limit: Instant,
    mine: bool,
    answered: impl Fn(),
) -> &'static str {
    let Some(mut events) = call.handle.take_events() else { return "failed" };
    let handle = call.handle.clone();
    let (mut active, mut silent) = (false, Instant::now() + HEARD_WITHIN);
    loop {
        tokio::select! {
            signal = next(signals, id) => match signal {
                Heard::Ringing if !active => call.tell(json!({ "type": "state", "state": "ringing" })),
                Heard::Ringing => {}
                Heard::Ended(reason) => return reason,
            },
            event = events.recv() => match event {
                Ok(CallEvent::MediaConnected) if !active => {
                    active = true;
                    answered();
                    call.tell(json!({ "type": "state", "state": "active" }));
                    if call.filming() {
                        call.handle.request_peer_keyframe(KeyframeUrgency::Immediate);
                    }
                }
                Ok(CallEvent::Closed(_)) | Err(_) => return why(signals, id).await,
                Ok(event) => if let Some(reason) = call.follow(event).await {
                    return reason;
                },
            },
            () = handle.wait_ended() => return why(signals, id).await,
            () = tokio::time::sleep_until(limit), if !active => return if mine { "unanswered" } else { "failed" },
            () = tokio::time::sleep_until(silent) => return "hungUp",
            () = tokio::time::sleep_until(call.asked.unwrap_or(silent)), if call.asked.is_some() => call.give_up(),
            message = read(browser) => {
                silent = Instant::now() + HEARD_WITHIN;
                match message {
                    Some(Message::Binary(bytes)) => call.take(&bytes),
                    Some(Message::Text(text)) => match command(&text) {
                        Some(Command::HangUp) => return "hungUp",
                        Some(command) => call.obey(command).await,
                        None => {}
                    },
                    Some(_) => {}
                    None => return "hungUp",
                }
            }
        }
    }
}

/// The next signal of this call. Never ends: without signals, the media still tells when the call is over.
async fn next(signals: &mut tokio::sync::broadcast::Receiver<(String, Heard)>, id: &str) -> Heard {
    use tokio::sync::broadcast::error::RecvError;
    loop {
        match signals.recv().await {
            Ok((of, heard)) if of == id => return heard,
            Ok(_) | Err(RecvError::Lagged(_)) => {}
            Err(RecvError::Closed) => std::future::pending().await,
        }
    }
}

/// The media can end before the signal that says why arrives.
async fn why(signals: &mut tokio::sync::broadcast::Receiver<(String, Heard)>, id: &str) -> &'static str {
    let ended = async {
        loop {
            if let Heard::Ended(reason) = next(signals, id).await {
                return reason;
            }
        }
    };
    tokio::time::timeout(Duration::from_millis(500), ended).await.unwrap_or("lost")
}

/// A call carried here, for the app to keep in the chat: WhatsApp does not tell a device about its own calls.
fn noted(kind: &'static str, id: &str, peer: &Jid, video: bool) -> Signal {
    Signal::new(
        kind,
        json!({
            "From": peer.to_string(),
            "CallCreator": peer.to_string(),
            "CallID": id,
            "Timestamp": events::moment(time::now_utc()),
            "Media": if video { "video" } else { "audio" },
            "IsFromMe": kind == "CallOffer",
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn media_crosses_the_socket_in_the_shape_both_sides_read() {
        let samples: Vec<i16> = (0..SAMPLES as i16).map(|x| x * 30 - 14_000).collect();
        let bytes = sound(&samples);
        assert_eq!((bytes[0], bytes.len()), (SOUND, 1 + SAMPLES * 2));
        assert_eq!(bytes[1..3], (-14_000i16).to_le_bytes());
        assert!(matches!(media(&bytes), Some(Media::Sound(x)) if x == samples));
        // A frame of another length would be refused by the library.
        assert!(media(&bytes[..100]).is_none());

        let unit = vec![0, 0, 0, 1, 0x67, 1, 2];
        let shown = VideoFrame::builder().data(unit.clone()).keyframe(true).orientation(3).timestamp(0x0102_0304);
        let bytes = picture(&shown.generation(1).build());
        assert_eq!(bytes[..PICTURE_HEADER], [PICTURE, 1, 3, 0, 4, 3, 2, 1]);
        let Some(Media::Picture { keyframe, frame }) = media(&bytes) else { panic!("a picture") };
        assert_eq!((keyframe, frame.data, frame.timestamp, frame.orientation), (true, unit, 0x0102_0304, 3));
        for broken in [&[][..], &[PICTURE, 1, 0, 0, 1, 2, 3, 4], &[9, 1, 2]] {
            assert!(media(broken).is_none());
        }
    }

    #[test]
    fn the_commands_of_the_browser_are_read() {
        assert_eq!(command(r#"{"type":"mute","on":true}"#), Some(Command::Mute { on: true }));
        assert_eq!(command(r#"{"type":"video","on":false}"#), Some(Command::Video { on: false }));
        assert_eq!(command(r#"{"type":"keyframe"}"#), Some(Command::Keyframe));
        assert_eq!(command(r#"{"type":"invite","jid":"77@lid"}"#), Some(Command::Invite { jid: "77@lid".into() }));
        assert_eq!(command(r#"{"type":"ring","jid":"77@lid"}"#), Some(Command::Ring { jid: "77@lid".into() }));
        assert_eq!(command(r#"{"type":"wave","jid":"77@lid"}"#), Some(Command::Wave { jid: "77@lid".into() }));
        assert_eq!(command(r#"{"type":"waveAll"}"#), Some(Command::WaveAll));
        assert_eq!(command(r#"{"type":"hangUp"}"#), Some(Command::HangUp));
        assert_eq!(command(r#"{"type":"other"}"#), None);
        assert_eq!(command("no"), None);
    }

    #[test]
    fn signals_say_when_it_rings_and_why_it_ended() {
        let creator: Jid = "77@lid".parse().unwrap();
        let (call_id, call_creator) = (String::from("C1"), creator);
        let reject = |reason: Option<&str>| CallAction::Reject {
            call_id: call_id.clone(),
            call_creator: call_creator.clone(),
            reason: reason.map(Into::into),
        };
        let terminate = |reason: Option<&str>| CallAction::Terminate {
            call_id: call_id.clone(),
            call_creator: call_creator.clone(),
            reason: reason.map(Into::into),
            duration: None,
            audio_duration: None,
        };
        let rings =
            CallAction::PreAccept { call_id: call_id.clone(), call_creator: call_creator.clone(), audio: vec![] };
        assert_eq!(heard(&rings), Some(Heard::Ringing));
        assert_eq!(heard(&reject(None)), Some(Heard::Ended("declined")));
        assert_eq!(heard(&reject(Some("busy"))), Some(Heard::Ended("busy")));
        assert_eq!(heard(&terminate(None)), Some(Heard::Ended("ended")));
        assert_eq!(heard(&terminate(Some("accepted_elsewhere"))), Some(Heard::Ended("elsewhere")));
        assert_eq!(heard(&CallAction::RelayLatency { call_id, call_creator }), None);
    }

    // Regression: in a voice call the phone turned to video, turning the camera on here said that it was refused.
    #[test]
    fn the_camera_goes_on_by_what_each_side_shows() {
        use VideoState::{Disabled, Enabled, Stopped, UpgradeRequestV2};
        for (requested, states, expected) in [
            (false, (Disabled, Disabled), Way::Ask),
            (true, (Disabled, UpgradeRequestV2), Way::Accept),
            (false, (Disabled, Enabled), Way::Resume),
            (false, (Stopped, Enabled), Way::Resume),
            (false, (Stopped, Stopped), Way::Resume),
            (false, (Disabled, Stopped), Way::Ask),
            (false, (Enabled, Enabled), Way::Nothing),
            (false, (UpgradeRequestV2, Disabled), Way::Nothing),
        ] {
            assert_eq!(way(requested, Some(states)), expected, "{states:?}");
        }
    }

    // Regression: a phone that only turned its own camera off showed as having refused ours.
    #[test]
    fn only_an_answer_to_our_request_refuses_it() {
        use VideoState::*;
        for (state, requested, asked, expected) in [
            (UpgradeRequestV2, true, false, "asking"),
            // Both asked at once.
            (UpgradeRequestV2, false, true, "on"),
            (UpgradeAccept, false, true, "on"),
            (Enabled, false, false, "on"),
            (Stopped, false, true, "off"),
            (Stopped, false, false, "off"),
            (UpgradeReject, false, true, "refused"),
            (UpgradeRejectByTimeout, false, true, "refused"),
            (Disabled, false, false, "voice"),
            (UpgradeCancelByTimeout, false, false, "voice"),
        ] {
            assert_eq!(shown(state, requested, asked), expected, "{state:?}");
        }
    }

    #[test]
    fn late_sound_gives_way_to_new_sound() {
        let ends = Ends::new();
        for i in 0..5 {
            ends.say(vec![i]);
        }
        let kept: Vec<_> = std::iter::from_fn(|| ends.microphone.1.try_recv().ok()).collect();
        assert_eq!(kept, [[2], [3], [4]]);
    }

    #[test]
    fn a_call_carried_here_is_noted_for_the_app() {
        let peer: Jid = "1555550100000@s.whatsapp.net".parse().unwrap();
        let placed = noted("CallOffer", "C1", &peer, true);
        assert_eq!(placed.kind, "CallOffer");
        assert_eq!(placed.data["From"], "1555550100000@s.whatsapp.net");
        assert_eq!((&placed.data["CallID"], &placed.data["Media"]), (&json!("C1"), &json!("video")));
        assert_eq!(placed.data["IsFromMe"], true);
        assert_eq!(noted("CallAccept", "C1", &peer, true).data["IsFromMe"], false);
    }
}
