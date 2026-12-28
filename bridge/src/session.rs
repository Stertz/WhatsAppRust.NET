//! One WhatsApp session: the library client, the hooks that wait for the app, and the account it is linked to.

use std::collections::HashMap;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::json;
use tokio::sync::{Notify, broadcast, oneshot};
use whatsapp_rust::prelude::{Bot, SqliteStore};
use whatsapp_rust::types::events::{Event, EventHandler, InboundMessage, ServerAck};
use whatsapp_rust::wacore::store::DevicePropsOverride;
use whatsapp_rust::wacore::types::call::{CallAction, IncomingCall};
use whatsapp_rust::waproto::protobuf::Message as _;
use whatsapp_rust::waproto::whatsapp as wa;
use whatsapp_rust::{Client, HistorySyncCaptureHook, HookResult, InboundDurabilityHook, PresencePolicy};

use crate::calls::{self, Heard};
use crate::directory::{Directory, Names};
use crate::events;
use crate::feed::{Feed, Signal};

const STORE: &str = "device.db";
const NAMES: &str = "names.jsonl";
/// The linked account, for the app: it reads the file before starting the bridge.
const IDENTITY: &str = "identity.json";

/// What happens while the QR code is on the screen.
#[derive(Debug, Clone)]
pub enum Pairing {
    Code { code: String, valid_for: Duration },
    Linked,
    Expired,
    Failed,
}

struct Shared {
    feed: Arc<Feed>,
    directory: Directory,
    identity: PathBuf,
    linked: AtomicBool,
    pairing: broadcast::Sender<Pairing>,
    acks: Mutex<HashMap<String, oneshot::Sender<ServerAck>>>,
    /// The calls ringing now: answering one takes the offer whole.
    offers: Mutex<HashMap<String, Box<IncomingCall>>>,
    heard: broadcast::Sender<(String, Heard)>,
    /// A call is up. A session carries one at a time.
    calling: AtomicBool,
}

impl Shared {
    fn link(&self, device: &str) {
        match write_identity(&self.identity, device) {
            Ok(()) => self.linked.store(true, Ordering::Release),
            Err(error) => log::error!("The linked account was not saved: {error}"),
        }
    }

    fn unlink(&self) {
        self.linked.store(false, Ordering::Release);
        if let Err(error) = std::fs::remove_file(&self.identity)
            && error.kind() != io::ErrorKind::NotFound
        {
            log::error!("The removed account is still saved: {error}");
        }
    }

    fn offers(&self) -> std::sync::MutexGuard<'_, HashMap<String, Box<IncomingCall>>> {
        self.offers.lock().unwrap_or_else(|x| x.into_inner())
    }

    /// Keeps the offer of a call while it rings, and tells the call that is up what WhatsApp says about it.
    fn follow_call(&self, call: &IncomingCall) {
        let id = call.action.call_id();
        match &call.action {
            // Retain direct and group offers that are still ringing; ended, offline and silent voice-chat
            // announcements are ignored so they never replace an answerable offer with the same id.
            CallAction::Offer { .. }
                if !call.offline && !call.offer_state.is_ended() && !call.is_voice_chat_announcement() =>
            {
                self.offers().insert(id.to_owned(), Box::new(call.clone()));
            }
            CallAction::Accept { .. } | CallAction::Reject { .. } | CallAction::Terminate { .. } => {
                self.offers().remove(id);
            }
            _ => {}
        }
        if let Some(heard) = calls::heard(&call.action) {
            let _ = self.heard.send((id.to_owned(), heard));
        }
    }

    fn end_call(&self, id: &str, reason: &'static str) {
        self.offers().remove(id);
        let _ = self.heard.send((id.to_owned(), Heard::Ended(reason)));
    }

    fn names(&self, names: Vec<Names>, kind: &'static str) {
        if !names.is_empty() && self.directory.save(names) {
            self.feed.push(Signal::new(kind, json!({})));
        }
    }
}

fn write_identity(path: &Path, device: &str) -> io::Result<()> {
    let fresh = path.with_extension("new");
    std::fs::write(&fresh, json!({ "jid": device }).to_string())?;
    std::fs::rename(fresh, path)
}

struct Hooks(Arc<Shared>);

#[async_trait::async_trait]
impl InboundDurabilityHook for Hooks {
    async fn on_messages(&self, client: Arc<Client>, batch: &[InboundMessage]) -> HookResult<()> {
        let own: Vec<String> =
            [client.pn(), client.lid()].into_iter().flatten().map(|x| x.to_non_ad().to_string()).collect();
        for item in batch {
            self.0.names(events::sender_names(item), "PushName");
        }
        if self.0.feed.store(batch.iter().map(|x| events::message(x, &own)).collect()).await {
            Ok(())
        } else {
            Err("the app did not store the messages".into())
        }
    }
}

#[async_trait::async_trait]
impl HistorySyncCaptureHook for Hooks {
    async fn on_history_sync(
        &self,
        _: Arc<Client>,
        _: &str,
        _: Option<wa::message::HistorySyncType>,
        compressed: &[u8],
    ) -> HookResult<()> {
        let compressed = compressed.to_vec();
        let (signal, names) = tokio::task::spawn_blocking(move || read_history(&compressed)).await??;
        self.0.names(names, "PushName");
        if self.0.feed.store(vec![signal]).await { Ok(()) } else { Err("the app did not store the history".into()) }
    }
}

/// A part of the history as the app reads it, and the names it brings.
fn read_history(compressed: &[u8]) -> io::Result<(Signal, Vec<Names>)> {
    /// More than any part WhatsApp sends; a larger one is broken.
    const LIMIT: u64 = 512 * 1024 * 1024;
    let mut inflated = Vec::new();
    flate2::read::ZlibDecoder::new(compressed).take(LIMIT).read_to_end(&mut inflated)?;
    let history = wa::HistorySync::decode_from_slice(&inflated).map_err(io::Error::other)?;
    let names = history
        .pushnames
        .iter()
        .filter_map(|x| {
            let name = x.pushname.clone().filter(|name| !name.is_empty())?;
            Some(Names { push_name: Some(name), ..Names::of(x.id.clone()?) })
        })
        .collect();
    Ok((events::history(&inflated), names))
}

impl EventHandler for Hooks {
    // Runs on the path that receives from WhatsApp, so it only notes and queues.
    fn handle_event(&self, event: Arc<Event>) {
        let shared = &self.0;
        match &*event {
            Event::PairingQrCode(qr) => {
                let _ = shared.pairing.send(Pairing::Code { code: qr.code.clone(), valid_for: qr.timeout });
            }
            // While a code to type is valid the connection goes on without QR codes.
            Event::PairingQrCodesExhausted(over) if !over.disconnected => {}
            Event::PairingQrCodesExhausted(_) => {
                let _ = shared.pairing.send(Pairing::Expired);
            }
            Event::PairSuccess(success) => {
                shared.link(&success.id.to_string());
                let _ = shared.pairing.send(Pairing::Linked);
            }
            Event::PairError(_) | Event::QrScannedWithoutMultidevice(_) => {
                let _ = shared.pairing.send(Pairing::Failed);
            }
            Event::LoggedOut(_) => {
                shared.unlink();
                shared.feed.push(Signal::new("LoggedOut", json!({})));
            }
            Event::ServerAck(ack) => {
                let waiting = shared.acks.lock().unwrap_or_else(|x| x.into_inner()).remove(&ack.id);
                if let Some(waiting) = waiting {
                    let _ = waiting.send(ack.clone());
                }
            }
            Event::BusinessStatusUpdate(_) => shared.names(events::contact_names(&event), "BusinessName"),
            Event::ContactUpdate(_) | Event::ContactRemoved(_) => {
                shared.names(events::contact_names(&event), "Contact");
            }
            _ => {
                match &*event {
                    Event::IncomingCall(call) => shared.follow_call(call),
                    Event::MissedCall(call) => shared.end_call(&call.call_id, "ended"),
                    Event::CallEndedElsewhere(call) => shared.end_call(&call.call_id, "elsewhere"),
                    _ => {}
                }
                for signal in events::translate(&event) {
                    shared.feed.push(signal);
                }
            }
        }
    }
}

pub struct Session {
    pub client: Arc<Client>,
    pub feed: Arc<Feed>,
    shared: Arc<Shared>,
    bot: Mutex<Option<Bot>>,
    /// Told when the session of a linked account ended for good, such as replaced by another copy of it.
    pub ended: Arc<Notify>,
}

/// Waits for the server to take a message; dropped without an answer, it stops waiting.
pub struct Confirmation<'a> {
    id: String,
    session: &'a Session,
    answer: oneshot::Receiver<ServerAck>,
}

impl Confirmation<'_> {
    pub async fn wait(&mut self, limit: Duration) -> Option<ServerAck> {
        tokio::time::timeout(limit, &mut self.answer).await.ok()?.ok()
    }
}

/// The right to carry the one call of the session, given back when dropped.
pub struct Turn(Arc<Shared>);

impl Drop for Turn {
    fn drop(&mut self) {
        self.0.calling.store(false, Ordering::Release);
    }
}

impl Drop for Confirmation<'_> {
    fn drop(&mut self) {
        self.session.shared.acks.lock().unwrap_or_else(|x| x.into_inner()).remove(&self.id);
    }
}

impl Session {
    pub async fn open(directory: &Path, device_name: &str) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        std::fs::create_dir_all(directory)?;
        let identity = directory.join(IDENTITY);
        let linked = identity.exists();
        if !linked {
            // A device that never finished linking, or that the phone removed: its keys are worthless.
            for name in [STORE, "device.db-wal", "device.db-shm", NAMES] {
                match std::fs::remove_file(directory.join(name)) {
                    Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error.into()),
                    _ => {}
                }
            }
        }
        let feed = Arc::new(Feed::default());
        let shared = Arc::new(Shared {
            feed: feed.clone(),
            directory: Directory::open(&directory.join(NAMES))?,
            identity,
            linked: AtomicBool::new(linked),
            pairing: broadcast::channel(16).0,
            acks: Mutex::default(),
            offers: Mutex::default(),
            heard: broadcast::channel(64).0,
            calling: AtomicBool::new(false),
        });
        let store = SqliteStore::open(&directory.join(STORE).to_string_lossy()).await?;
        let bot = Bot::builder()
            .with_backend(store)
            .with_device_props(DevicePropsOverride::new().with_os(device_name))
            // The app says when the user is online. Announced on every connection, the phone would stop notifying.
            .with_presence_policy(PresencePolicy::Manual)
            .with_inbound_durability_hook(Hooks(shared.clone()))
            .with_history_sync_capture_hook(Hooks(shared.clone()))
            .with_event_handler(Hooks(shared.clone()))
            .build()
            .await?;
        Ok(Self { client: bot.client(), feed, shared, bot: Mutex::new(Some(bot)), ended: Arc::default() })
    }

    pub fn is_linked(&self) -> bool {
        self.shared.linked.load(Ordering::Acquire)
    }

    pub fn names(&self) -> Vec<Names> {
        self.shared.directory.all()
    }

    pub fn save_names(&self, names: Vec<Names>) {
        self.shared.directory.save(names);
    }

    /// Connects and stays connected; false when it had already started.
    pub fn start(&self) -> bool {
        let Some(bot) = self.bot.lock().unwrap_or_else(|x| x.into_inner()).take() else {
            return false;
        };
        let (shared, ended) = (self.shared.clone(), self.ended.clone());
        tokio::spawn(async move {
            let reason = bot.run().await;
            log::warn!("The session ended: {reason:?}");
            // The library does not connect again after this. A new process does, and the app starts one.
            if shared.linked.load(Ordering::Acquire) {
                ended.notify_one();
            }
        });
        true
    }

    pub fn pairing(&self) -> broadcast::Receiver<Pairing> {
        self.shared.pairing.subscribe()
    }

    /// To be called before sending: the answer can come before the send returns.
    pub fn confirmation(&self, id: &str) -> Confirmation<'_> {
        let (sender, answer) = oneshot::channel();
        self.shared.acks.lock().unwrap_or_else(|x| x.into_inner()).insert(id.to_owned(), sender);
        Confirmation { id: id.to_owned(), session: self, answer }
    }

    /// None while another call is up.
    pub fn call_turn(&self) -> Option<Turn> {
        (!self.shared.calling.swap(true, Ordering::AcqRel)).then(|| Turn(self.shared.clone()))
    }

    /// The offer of a call that still rings. It is taken: a call is answered once.
    pub fn take_offer(&self, id: &str) -> Option<Box<IncomingCall>> {
        self.shared.offers().remove(id)
    }

    /// Reads a ringing offer without consuming it (for pre-accepting a group call invite).
    pub fn peek_offer(&self, id: &str) -> Option<Box<IncomingCall>> {
        self.shared.offers().get(id).cloned()
    }

    pub fn call_signals(&self) -> broadcast::Receiver<(String, Heard)> {
        self.shared.heard.subscribe()
    }

    /// Forgets the account after WhatsApp removed this device from it.
    pub fn forget(&self) {
        self.shared.unlink();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn a_part_of_the_history_goes_whole_to_the_app_and_its_names_to_the_directory() {
        let mut history = wa::HistorySync::default();
        history.progress = Some(40);
        for (id, name) in [("1@s.whatsapp.net", "Ana"), ("2@s.whatsapp.net", "")] {
            let mut push = wa::Pushname::default();
            push.id = Some(id.into());
            push.pushname = Some(name.into());
            history.pushnames.push(push);
        }
        let bytes = history.encode_to_vec();
        let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        encoder.write_all(&bytes).unwrap();

        let (signal, names) = read_history(&encoder.finish().unwrap()).unwrap();
        assert_eq!(signal, events::history(&bytes));
        assert_eq!(names, [Names { push_name: Some("Ana".into()), ..Names::of("1@s.whatsapp.net") }]);
        assert!(read_history(b"broken").is_err());
    }

    #[test]
    fn a_voice_chat_announcement_never_replaces_an_answerable_offer() {
        let dir = std::env::temp_dir().join(format!("whatsapp-bridge-session-test-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let shared = Shared {
            feed: Arc::new(Feed::default()),
            directory: Directory::open(&dir.join(NAMES)).unwrap(),
            identity: dir.join(IDENTITY),
            linked: AtomicBool::new(false),
            pairing: broadcast::channel(4).0,
            acks: Mutex::default(),
            offers: Mutex::default(),
            heard: broadcast::channel(4).0,
            calling: AtomicBool::new(false),
        };
        let creator: whatsapp_rust::Jid = "77@lid".parse().unwrap();
        let group: whatsapp_rust::Jid = "444@g.us".parse().unwrap();
        let ringing = IncomingCall::builder()
            .from(creator.clone())
            .stanza_id("S1".into())
            .offline(false)
            .action(CallAction::Offer {
                call_id: "C1".into(),
                call_creator: creator.clone(),
                caller_pn: None,
                caller_country_code: None,
                device_class: None,
                joinable: true,
                is_video: false,
                audio: vec![],
                group_jid: Some(group.clone()),
            })
            .build();
        let announcement = IncomingCall::builder()
            .from(creator.clone())
            .stanza_id("S2".into())
            .offline(false)
            .is_lightweight(true)
            .silence_reason("vc_init".into())
            .action(CallAction::Offer {
                call_id: "C1".into(),
                call_creator: creator,
                caller_pn: None,
                caller_country_code: None,
                device_class: None,
                joinable: true,
                is_video: false,
                audio: vec![],
                group_jid: Some(group),
            })
            .build();
        assert!(announcement.is_voice_chat_announcement());

        shared.follow_call(&ringing);
        shared.follow_call(&announcement);
        let kept = shared.offers().get("C1").cloned().expect("answerable offer retained");
        assert_eq!(kept.stanza_id, "S1");
        assert!(!kept.is_lightweight);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
