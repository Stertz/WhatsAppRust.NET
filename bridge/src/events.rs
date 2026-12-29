//! What the app reads of each event of WhatsApp. The names and shapes are the contract with the .NET client;
//! `contract/events.ndjson` holds one example of each, checked by the tests of both sides.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use chrono::{DateTime, SecondsFormat, Utc};
use serde_json::{Value, json};
use whatsapp_rust::types::events::{DecryptFailMode, Event, InboundMessage, MarkChatAsReadUpdate, UnavailableType};
use whatsapp_rust::types::message::{MessageInfo, MessageSource};
use whatsapp_rust::types::presence::{ChatActivity, PresenceStatus, ReceiptType};
use whatsapp_rust::wacore::stanza::groups::{GroupNotificationAction as Change, GroupParticipantInfo};
use whatsapp_rust::wacore::types::call::{CallAction, ElsewhereOutcome, IncomingCall};
use whatsapp_rust::wacore_binary::JidExt as _;
use whatsapp_rust::waproto::protobuf::Message as _;
use whatsapp_rust::{Jid, ReachoutTimelock, Timestamp, time};

use crate::directory::Names;
use crate::feed::Signal;

pub fn moment(at: Timestamp) -> String {
    DateTime::<Utc>::from_timestamp_millis(at.as_millis())
        .unwrap_or_default()
        .to_rfc3339_opts(SecondsFormat::Millis, true)
}

/// The same for the seconds since 1970 WhatsApp writes in some answers.
pub fn seconds(at: i64) -> Option<String> {
    Some(DateTime::<Utc>::from_timestamp(at, 0)?.to_rfc3339_opts(SecondsFormat::Millis, true))
}

/// When a restriction ends, if WhatsApp says.
pub fn ends_at(restriction: &ReachoutTimelock) -> Option<String> {
    seconds(restriction.time_enforcement_ends.as_ref()?.parse().ok()?)
}

pub fn protobuf(kind: &str, bytes: &[u8]) -> Value {
    json!({ "protobufType": kind, "protobuf": STANDARD.encode(bytes) })
}

fn text(jid: Option<&Jid>) -> String {
    jid.map(ToString::to_string).unwrap_or_default()
}

/// A message as the app reads it. `own` are the ids of the account, which a vote in one of its polls is locked with.
pub fn message(item: &InboundMessage, own: &[String]) -> Signal {
    Signal::new(
        "Message",
        json!({
            "Info": with(info_fields(&item.info), json!({ "Own": own })),
            "Message": protobuf("WAWebProtobufsE2E.Message", &item.message.encode_to_vec()),
        }),
    )
}

fn info_fields(info: &MessageInfo) -> Value {
    let source = &info.source;
    json!({
        "ID": info.id.to_string(),
        "Chat": source.chat.to_string(),
        "Sender": source.sender.to_string(),
        "SenderAlt": text(source.sender_alt.as_ref()),
        "RecipientAlt": text(source.recipient_alt.as_ref()),
        "IsFromMe": source.is_from_me,
        "PushName": info.push_name.to_string(),
        "Timestamp": moment(info.timestamp),
    })
}

pub fn history(inflated: &[u8]) -> Signal {
    Signal::new("HistorySync", json!({ "Data": protobuf("WAWebProtobufsHistorySync.HistorySync", inflated) }))
}

/// The answer of the phone to a file asked again: the new path, or nothing when the phone does not have it either.
pub fn media_retry(chat: &str, id: &str, from_me: bool, path: Option<&str>) -> Signal {
    Signal::new("MediaRetry", json!({ "ChatID": chat, "MessageID": id, "FromMe": from_me, "DirectPath": path }))
}

/// The names a message carries: the one the sender chose and, for a business, the verified one. They are kept under
/// both ids of the sender, as either can be asked later.
pub fn sender_names(item: &InboundMessage) -> Vec<Names> {
    let source = &item.info.source;
    if source.is_from_me {
        return vec![];
    }
    let push = Some(item.info.push_name.to_string()).filter(|x| !x.is_empty());
    let business = item.info.verified_name.as_ref().and_then(|x| x.name.clone());
    if push.is_none() && business.is_none() {
        return vec![];
    }
    people([Some(&source.sender), source.sender_alt.as_ref()], |names| {
        names.push_name.clone_from(&push);
        names.business_name.clone_from(&business);
    })
}

fn people<const N: usize>(jids: [Option<&Jid>; N], fill: impl Fn(&mut Names)) -> Vec<Names> {
    jids.into_iter()
        .flatten()
        .filter(|jid| jid.is_pn() || jid.is_lid())
        .map(|jid| {
            let mut names = Names::of(jid.to_non_ad().to_string());
            fill(&mut names);
            names
        })
        .collect()
}

/// The names an event of the address book brings.
pub fn contact_names(event: &Event) -> Vec<Names> {
    match event {
        Event::ContactUpdate(update) => {
            let action = &update.action;
            let other = |jid: &Option<String>| jid.as_deref().and_then(|x| x.parse::<Jid>().ok());
            let (phone, private) = (other(&action.pn_jid), other(&action.lid_jid));
            let mut found = people([Some(&update.jid), phone.as_ref(), private.as_ref()], |names| {
                names.full_name = Some(action.full_name.clone().unwrap_or_default());
                names.first_name = Some(action.first_name.clone().unwrap_or_default());
            });
            found.sort_by(|a, b| a.jid.cmp(&b.jid));
            found.dedup_by(|a, b| a.jid == b.jid);
            found
        }
        Event::ContactRemoved(removed) => people([Some(&removed.jid)], |names| {
            names.full_name = Some(String::new());
            names.first_name = Some(String::new());
        }),
        Event::BusinessStatusUpdate(update) => update.verified_name.as_ref().map_or(vec![], |name| {
            people([Some(&update.jid), update.target_jid.as_ref()], |names| names.business_name = Some(name.clone()))
        }),
        _ => vec![],
    }
}

fn setting(kind: &'static str, jid: &Jid, at: Timestamp, action: &str, bytes: &[u8]) -> Signal {
    Signal::new(kind, json!({ "JID": jid.to_string(), "Timestamp": moment(at), "Action": protobuf(action, bytes) }))
}

fn source_fields(source: &MessageSource) -> Value {
    json!({
        "Chat": source.chat.to_string(),
        "Sender": source.sender.to_string(),
        "SenderAlt": text(source.sender_alt.as_ref()),
        "IsFromMe": source.is_from_me,
        "IsGroup": source.is_group,
    })
}

fn with(mut base: Value, more: Value) -> Value {
    if let (Value::Object(base), Value::Object(more)) = (&mut base, more) {
        base.extend(more);
    }
    base
}

/// The events of the bus the app reads. Messages and history do not come this way: their hooks wait for the app.
pub fn translate(event: &Event) -> Vec<Signal> {
    match event {
        // Only messages the hook does not see (asked again from the phone) come here without having been stored.
        Event::Messages(batch) if !batch.hook_committed => {
            batch.messages.iter().filter(|x| !x.info.source.chat.is_newsletter()).map(|x| message(x, &[])).collect()
        }
        // WhatsApp keeps what opens only once on the phone and tells the other devices just that it came.
        Event::UndecryptableMessage(x)
            if x.unavailable_type == UnavailableType::ViewOnce && !x.info.source.chat.is_newsletter() =>
        {
            vec![Signal::new("ViewOnce", json!({ "Info": info_fields(&x.info) }))]
        }
        // The message itself comes later, with the same id, when the retry works. WhatsApp hides the ones it says to.
        Event::UndecryptableMessage(x)
            if x.decrypt_fail_mode == DecryptFailMode::Show && !x.info.source.chat.is_newsletter() =>
        {
            vec![Signal::new("Undecryptable", json!({ "Info": info_fields(&x.info) }))]
        }
        Event::Receipt(receipt) => {
            let kind = match &receipt.r#type {
                ReceiptType::Delivered => "",
                ReceiptType::Read => "read",
                ReceiptType::ReadSelf => "read-self",
                ReceiptType::Played => "played",
                // The other kinds say nothing about who received the message.
                _ => return vec![],
            };
            vec![Signal::new(
                "Receipt",
                with(
                    source_fields(&receipt.source),
                    json!({
                        "MessageIDs": receipt.message_ids.iter().map(ToString::to_string).collect::<Vec<_>>(),
                        "Type": kind,
                        "Timestamp": moment(receipt.timestamp),
                    }),
                ),
            )]
        }
        Event::ChatPresence(update) => {
            let (state, media) = match update.state {
                ChatActivity::Typing => ("composing", ""),
                ChatActivity::RecordingAudio => ("composing", "audio"),
                _ => ("paused", ""),
            };
            vec![Signal::new(
                "ChatPresence",
                with(source_fields(&update.source), json!({ "State": state, "Media": media })),
            )]
        }
        Event::Presence(update) => vec![Signal::new(
            "Presence",
            json!({
                "From": update.from.to_string(),
                "Unavailable": update.status == PresenceStatus::Unavailable,
                "LastSeen": update.last_seen.map(moment),
            }),
        )],
        Event::PinUpdate(x) => {
            vec![setting("Pin", &x.jid, x.timestamp, "WASyncAction.PinAction", &x.action.encode_to_vec())]
        }
        Event::MuteUpdate(x) => {
            vec![setting("Mute", &x.jid, x.timestamp, "WASyncAction.MuteAction", &x.action.encode_to_vec())]
        }
        Event::ArchiveUpdate(x) => {
            vec![setting("Archive", &x.jid, x.timestamp, "WASyncAction.ArchiveChatAction", &x.action.encode_to_vec())]
        }
        Event::MarkChatAsReadUpdate(MarkChatAsReadUpdate { jid, timestamp, action, .. }) => {
            vec![setting(
                "MarkChatAsRead",
                jid,
                *timestamp,
                "WASyncAction.MarkChatAsReadAction",
                &action.encode_to_vec(),
            )]
        }
        Event::StarUpdate(x) => vec![Signal::new(
            "Star",
            json!({
                "ChatJID": x.chat_jid.to_string(),
                "MessageID": x.message_id,
                "IsFromMe": x.from_me,
                "Timestamp": moment(x.timestamp),
                "Action": protobuf("WASyncAction.StarAction", &x.action.encode_to_vec()),
            }),
        )],
        Event::FavoriteStickerUpdate(x) => vec![Signal::new(
            "FavoriteSticker",
            json!({
                "FileHash": x.filehash,
                "Timestamp": moment(x.timestamp),
                "Action": protobuf("WASyncAction.StickerAction", &x.action.encode_to_vec()),
            }),
        )],
        Event::RemoveRecentStickerUpdate(x) => {
            vec![Signal::new("ForgetSticker", json!({ "FileHash": x.filehash, "Timestamp": moment(x.timestamp) }))]
        }
        Event::DeleteMessageForMeUpdate(x) => vec![Signal::new(
            "DeleteForMe",
            json!({
                "ChatJID": x.chat_jid.to_string(),
                "MessageID": x.message_id,
                "IsFromMe": x.from_me,
                "Timestamp": moment(x.timestamp),
            }),
        )],
        Event::FavoritesUpdate(x) => vec![Signal::new(
            "Favorites",
            json!({
                "Chats": x.action.favorites.iter().filter_map(|f| f.id.clone()).collect::<Vec<_>>(),
                "Timestamp": moment(x.timestamp),
            }),
        )],
        Event::ClearChatUpdate(x) => vec![Signal::new(
            "ClearChat",
            json!({
                "JID": x.jid.to_string(),
                "DeleteStarred": x.delete_starred,
                "DeleteMedia": x.delete_media,
                "Timestamp": moment(x.timestamp),
            }),
        )],
        Event::DeleteChatUpdate(x) => vec![Signal::new(
            "DeleteChat",
            json!({
                "JID": x.jid.to_string(),
                "DeleteMedia": x.delete_media,
                "Timestamp": moment(x.timestamp),
            }),
        )],
        Event::LockChatUpdate(x) => vec![Signal::new(
            "LockChat",
            json!({
                "JID": x.jid.to_string(),
                "Locked": x.action.locked.unwrap_or(false),
                "Timestamp": moment(x.timestamp),
            }),
        )],
        Event::UserStatusMuteUpdate(x) => vec![Signal::new(
            "StatusMute",
            json!({
                "JID": x.jid.to_string(),
                "Muted": x.muted,
                "Timestamp": moment(x.timestamp),
            }),
        )],
        Event::DisableLinkPreviewsUpdate(x) => vec![Signal::new(
            "LinkPreviews",
            json!({
                "Disabled": x.previews_disabled,
                "Timestamp": moment(x.timestamp),
            }),
        )],
        Event::UnarchiveChatsSettingUpdate(x) => vec![Signal::new(
            "KeepArchived",
            json!({
                "Keep": !x.unarchive_chats,
                "Timestamp": moment(x.timestamp),
            }),
        )],
        Event::CallLogHistory(x) => vec![Signal::new(
            "CallLogHistory",
            json!({
                "CallCreator": x.call_creator_jid.as_ref().map(ToString::to_string),
                "FromMe": x.from_me,
                "Timestamp": x.timestamp.map(moment),
                "SyncType": x.sync_type,
                "ChunkOrder": x.chunk_order,
                "Record": protobuf("WACallLog.CallLogRecord", &x.record.encode_to_vec()),
            }),
        )],
        Event::CallLogSync(x) => vec![Signal::new(
            "CallLogSync",
            json!({
                "CallCreator": x.call_creator_jid.to_string(),
                "CallID": x.call_id,
                "FromMe": x.from_me,
                "Timestamp": moment(x.timestamp),
                "Record": protobuf("WACallLog.CallLogRecord", &x.record.encode_to_vec()),
            }),
        )],
        Event::ChatAssignmentUpdate(x) => vec![Signal::new(
            "ChatAssignment",
            json!({
                "ChatJID": x.chat_jid.to_string(),
                "AgentID": x.agent_id,
            }),
        )],
        Event::ClientExpirationChanged(x) => vec![Signal::new(
            "ClientExpiration",
            json!({
                "ExpiresAt": x.expires_at.and_then(seconds),
                "Version": format!("{}.{}.{}", x.version.0, x.version.1, x.version.2),
                "Withdrawn": x.withdrawn,
            }),
        )],
        Event::ClientOutdated(_) => vec![Signal::new("ClientOutdated", json!({}))],
        Event::CompanionCodeRequest(x) => vec![Signal::new(
            "CompanionCodeRequest",
            json!({
                "Platform": x.platform,
                "Display": x.display,
                "TimeoutSeconds": x.timeout.as_secs(),
            }),
        )],
        Event::ConnectFailure(x) => vec![Signal::new(
            "ConnectFailure",
            json!({
                "Reason": x.reason,
                "Message": x.message,
            }),
        )],
        Event::ContactNumberChanged(x) => vec![Signal::new(
            "ContactNumberChanged",
            json!({
                "OldJID": x.old_jid.to_string(),
                "NewJID": x.new_jid.to_string(),
                "OldLID": x.old_lid.as_ref().map(ToString::to_string),
                "NewLID": x.new_lid.as_ref().map(ToString::to_string),
                "Timestamp": moment(x.timestamp),
            }),
        )],
        Event::ContactSyncRequested(x) => vec![Signal::new(
            "ContactSyncRequested",
            json!({
                "After": x.after.map(moment),
                "Timestamp": moment(x.timestamp),
            }),
        )],
        Event::ContactUpdated(x) => vec![Signal::new(
            "ContactUpdated",
            json!({
                "JID": x.jid.to_string(),
                "Timestamp": moment(x.timestamp),
            }),
        )],
        Event::DeviceAgentUpdate(x) => vec![Signal::new(
            "DeviceAgent",
            json!({
                "AgentID": x.agent_id,
                "Agent": x.agent,
            }),
        )],
        Event::DeviceListUpdate(x) => vec![Signal::new(
            "DeviceList",
            json!({
                "User": x.user.to_string(),
                "LidUser": x.lid_user.as_ref().map(ToString::to_string),
                "UpdateType": x.update_type,
                "Devices": x.devices,
                "ContactHash": x.contact_hash,
            }),
        )],
        Event::DisappearingModeChanged(x) => vec![Signal::new(
            "DisappearingMode",
            json!({
                "From": x.from.to_string(),
                "Duration": x.duration,
                "Timestamp": moment(x.setting_timestamp),
            }),
        )],
        Event::FullHistorySyncOnDemandResponse(x) => vec![Signal::new(
            "FullHistoryResponse",
            json!({
                "RequestID": x.request_id,
                "StanzaID": x.stanza_id,
                "ResponseCode": x.response_code.map(|c| format!("{c:?}")),
            }),
        )],
        Event::IdentityChange(x) => vec![Signal::new(
            "IdentityChange",
            json!({
                "User": x.user.to_string(),
                "LidUser": x.lid_user.as_ref().map(ToString::to_string),
                "Implicit": x.implicit,
                "PreviousKey": x.previous_identity_key.as_ref().map(|k| STANDARD.encode(k)),
                "CurrentKey": x.current_identity_key.as_ref().map(|k| STANDARD.encode(k)),
            }),
        )],
        Event::LabelSublistUpdate(x) => vec![Signal::new(
            "LabelSublist",
            json!({
                "PredefinedID": x.predefined_id,
                "ChatJID": x.chat_jid.to_string(),
                "Change": x.change,
                "Timestamp": x.action_timestamp.map(moment),
            }),
        )],
        Event::NewsletterLiveUpdate(x) => vec![Signal::new(
            "NewsletterLive",
            json!({
                "NewsletterJID": x.newsletter_jid.to_string(),
                "Messages": x.messages,
            }),
        )],
        Event::NoteEditUpdate(x) => vec![Signal::new(
            "NoteEdit",
            json!({
                "ID": x.id,
                "Timestamp": moment(x.timestamp),
                "Action": protobuf("WASyncAction.NoteEditAction", &x.action.encode_to_vec()),
            }),
        )],
        Event::OfflineSyncCompleted(x) => vec![Signal::new("OfflineSyncCompleted", json!({ "Count": x.count }))],
        Event::OfflineSyncInterrupted(x) => {
            vec![Signal::new("OfflineSyncInterrupted", json!({ "Total": x.total, "Delivered": x.delivered }))]
        }
        Event::OfflineSyncPreview(x) => vec![Signal::new(
            "OfflineSyncPreview",
            json!({
                "Total": x.total,
                "AppDataChanges": x.app_data_changes,
                "Messages": x.messages,
                "Notifications": x.notifications,
                "Receipts": x.receipts,
                "Calls": x.calls,
                "Statuses": x.statuses,
            }),
        )],
        Event::OwnUsernameUpdate(x) => vec![Signal::new(
            "OwnUsername",
            json!({
                "LID": x.lid.to_string(),
                "Info": x.info,
            }),
        )],
        Event::PairPasskeyConfirmation(x) => vec![Signal::new(
            "PairPasskeyConfirmation",
            json!({
                "Code": x.code,
                "SkipHandoffUx": x.skip_handoff_ux,
            }),
        )],
        Event::PairPasskeyError(x) => vec![Signal::new(
            "PairPasskeyError",
            json!({
                "Error": x.error,
                "Continuation": x.continuation,
            }),
        )],
        Event::PairPasskeyRequest(x) => vec![Signal::new(
            "PairPasskeyRequest",
            json!({
                "RequestOptionsJson": x.request_options_json,
            }),
        )],
        Event::PairingCodeRefresh(x) => {
            vec![Signal::new("PairingCodeRefresh", json!({ "ForceManual": x.force_manual }))]
        }
        Event::RetiredPushNameUpdate(_) => vec![Signal::new("RetiredPushName", json!({}))],
        Event::SelfPushNameUpdated(x) => vec![Signal::new(
            "SelfPushName",
            json!({
                "FromServer": x.from_server,
                "OldName": x.old_name,
                "NewName": x.new_name,
            }),
        )],
        Event::StatusPrivacyUpdate(x) => vec![Signal::new(
            "StatusPrivacy",
            json!({
                "Timestamp": moment(x.timestamp),
                "Action": protobuf("WASyncAction.StatusPrivacyAction", &x.action.encode_to_vec()),
            }),
        )],
        Event::StreamError(x) => vec![Signal::new("StreamError", json!({ "Code": x.code }))],
        Event::UsernameDelete(x) => vec![Signal::new(
            "UsernameDelete",
            json!({
                "LID": x.lid.to_string(),
                "DisplayName": x.display_name,
            }),
        )],
        Event::UsernameSet(x) => vec![Signal::new(
            "UsernameSet",
            json!({
                "LID": x.lid.to_string(),
                "Username": x.username,
            }),
        )],
        Event::GroupUpdate(x) => vec![Signal::new(
            "Group",
            with(
                json!({
                    "JID": x.group_jid.to_string(),
                    "By": text(x.participant.as_ref()),
                    "ByAlt": text(x.participant_pn.as_ref()),
                    "Timestamp": moment(x.timestamp),
                    "Change": x.action.tag_name(),
                }),
                group_change(&x.action),
            ),
        )],
        Event::PictureUpdate(x) => vec![Signal::new(
            "Picture",
            json!({
                "JID": x.jid.to_string(),
                "By": text(x.author.as_ref()),
                "PictureID": x.picture_id,
                "Removed": x.removed,
                "Timestamp": moment(x.timestamp),
            }),
        )],
        Event::UserAboutUpdate(x) => vec![Signal::new(
            "About",
            json!({ "JID": x.jid.to_string(), "Text": x.status, "Timestamp": moment(x.timestamp) }),
        )],
        Event::LabelEditUpdate(x) => vec![Signal::new(
            "Label",
            json!({
                "ID": x.label_id,
                "Timestamp": moment(x.timestamp),
                "Action": protobuf("WASyncAction.LabelEditAction", &x.action.encode_to_vec()),
            }),
        )],
        Event::LabelAssociationUpdate(x) => {
            vec![labeled(&x.label_id, &x.chat_jid, None, x.action.labeled, x.timestamp)]
        }
        Event::MessageLabelAssociationUpdate(x) => {
            vec![labeled(&x.label_id, &x.chat_jid, Some(&x.message_id), x.action.labeled, x.timestamp)]
        }
        Event::QuickReplyUpdate(x) => vec![Signal::new(
            "QuickReply",
            json!({
                "ID": x.id,
                "Timestamp": moment(x.timestamp),
                "Action": protobuf("WASyncAction.QuickReplyAction", &x.action.encode_to_vec()),
            }),
        )],
        Event::Connected(_) => vec![Signal::new("Connection", json!({ "IsConnected": true }))],
        Event::Disconnected(_) => vec![Signal::new("Connection", json!({ "IsConnected": false }))],
        Event::StreamReplaced(_) => vec![Signal::new("Replaced", json!({}))],
        Event::TemporaryBan(x) => {
            vec![Signal::new("TemporaryBan", json!({ "Reason": x.code.to_string(), "Seconds": x.expire.as_secs() }))]
        }
        Event::ReachoutTimelockUpdate(x) => vec![Signal::new(
            "Restriction",
            json!({ "IsActive": x.state.is_active, "Kind": x.state.enforcement_type, "EndsAt": ends_at(&x.state) }),
        )],
        // The time of a scheduled message came: with the key, the sealed message that arrived before opens.
        Event::ScheduledMessageRevealed(x) => vec![Signal::new(
            "ScheduledRevealed",
            json!({
                "KeyID": x.reveal_key_id.to_string(),
                "Key": STANDARD.encode(x.reveal_key.as_bytes()),
                "Chat": x.chat.as_ref().map(ToString::to_string),
            }),
        )],
        Event::ScheduledMessagePosted(x) => vec![Signal::new(
            "ScheduledPosted",
            json!({ "KeyID": x.reveal_key_id.to_string(), "WasPosted": x.was_posted(), "Status": x.status.to_string() }),
        )],
        Event::ChatThemeUpdate(x) => vec![Signal::new(
            "Theme",
            json!({
                "JID": x.chat.to_string(),
                "By": x.sender.to_string(),
                "IsFromMe": x.is_from_me,
                "Timestamp": moment(x.timestamp),
                "Removed": x.clear_theme,
                "Theme": x.theme.as_ref().and_then(|x| x.to_proto().ok()).map(|x| {
                    protobuf("WAWebProtobufsE2E.Message.ChatThemeSetting", &x.encode_to_vec())
                }),
            }),
        )],
        Event::IncomingCall(call) => calls(call),
        // A call the phone missed while this device was away: it rang and ended.
        Event::MissedCall(x) => vec![
            ended_call("CallOffer", &x.from, &x.call_id, x.timestamp),
            ended_call("CallTerminate", &x.from, &x.call_id, x.timestamp),
        ],
        Event::CallEndedElsewhere(x) => {
            let answer = if x.outcome == ElsewhereOutcome::Accepted { "CallAccept" } else { "CallReject" };
            let mut signals = vec![
                ended_call("CallOffer", &x.from, &x.call_id, x.timestamp),
                ended_call(answer, &x.from, &x.call_id, x.timestamp),
            ];
            if answer == "CallAccept" {
                signals.push(ended_call("CallTerminate", &x.from, &x.call_id, x.timestamp));
            }
            signals
        }
        Event::AppStateSyncFailed(failed) => {
            let named = |names: &Vec<String>, reason: &str| {
                names
                    .iter()
                    .map(|name| Signal::new("AppStateSyncError", json!({ "Name": name, "Error": reason })))
                    .collect::<Vec<_>>()
            };
            [named(&failed.fatal, "refused"), named(&failed.retryable, "interrupted")].concat()
        }
        _ => vec![],
    }
}

fn labeled(label: &str, chat: &Jid, message: Option<&str>, on: Option<bool>, at: Timestamp) -> Signal {
    Signal::new(
        "Labeled",
        json!({
            "LabelID": label,
            "ChatJID": chat.to_string(),
            "MessageID": message,
            "On": on.unwrap_or(false),
            "Timestamp": moment(at),
        }),
    )
}

/// What a change of a group carries. The name of the change says how to read it.
fn group_change(action: &Change) -> Value {
    let people = |list: &[GroupParticipantInfo]| {
        let person =
            |x: &GroupParticipantInfo| json!({ "JID": x.jid.to_string(), "Alt": text(x.phone_number.as_ref()) });
        json!({ "People": list.iter().map(person).collect::<Vec<_>>() })
    };
    match action {
        Change::Add { participants, .. }
        | Change::Remove { participants, .. }
        | Change::Promote { participants, .. }
        | Change::Demote { participants, .. }
        | Change::Modify { participants, .. } => people(participants),
        Change::CreatedMembershipRequests { requests, .. } => people(requests),
        Change::RevokedMembershipRequests { participants, .. } => {
            json!({ "People": participants.iter().map(|x| json!({ "JID": x.to_string(), "Alt": "" })).collect::<Vec<_>>() })
        }
        Change::Subject { subject, .. } => json!({ "Text": subject }),
        Change::Description { description, .. } => json!({ "Text": description }),
        Change::MemberAddMode { mode, .. } => json!({ "Text": mode }),
        Change::MembershipApprovalMode { enabled, .. } => json!({ "On": enabled }),
        Change::Ephemeral { expiration, .. } => json!({ "Seconds": expiration }),
        _ => json!({}),
    }
}

fn ended_call(kind: &'static str, from: &Jid, id: &str, at: Timestamp) -> Signal {
    let from = from.to_string();
    Signal::new(kind, json!({ "From": from, "CallCreator": from, "CallID": id, "Timestamp": moment(at) }))
}

fn calls(call: &IncomingCall) -> Vec<Signal> {
    let (kind, id, creator) = match &call.action {
        CallAction::Offer { call_id, call_creator, .. } => ("CallOffer", call_id, call_creator),
        CallAction::OfferNotice { call_id, call_creator, .. } => ("CallOfferNotice", call_id, call_creator),
        CallAction::Accept { call_id, call_creator, .. } => ("CallAccept", call_id, call_creator),
        CallAction::Reject { call_id, call_creator, .. } => ("CallReject", call_id, call_creator),
        CallAction::Terminate { call_id, call_creator, .. } => ("CallTerminate", call_id, call_creator),
        _ => return vec![],
    };
    let mut data = json!({
        "From": call.from.to_string(),
        "CallCreator": creator.to_string(),
        "CallID": id,
        "Timestamp": moment(call.timestamp.unwrap_or_else(time::now_utc)),
    });
    let more = match &call.action {
        CallAction::Offer { caller_pn, is_video, group_jid, .. } => {
            let mut offer = json!({
                "CallCreatorAlt": text(caller_pn.as_ref()),
                "Media": if *is_video { "video" } else { "audio" },
                "GroupJID": text(group_jid.as_ref()),
            });
            if call.is_lightweight {
                offer = with(offer, json!({ "IsLightweight": true }));
                if let Some(reason) = &call.silence_reason {
                    offer = with(offer, json!({ "SilenceReason": reason }));
                }
            }
            offer
        }
        CallAction::OfferNotice { is_video, is_group, .. } => json!({
            "Media": if *is_video { "video" } else { "audio" },
            "Type": if *is_group { "group" } else { "" },
        }),
        _ => Value::Null,
    };
    data = with(data, more);
    vec![Signal::new(kind, data)]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use whatsapp_rust::types::events::*;
    use whatsapp_rust::types::message::AddressingMode;
    use whatsapp_rust::wacore::libsignal::crypto::aes_256_gcm_encrypt;
    use whatsapp_rust::wacore::poll;
    use whatsapp_rust::wacore::types::call::{CallEndedElsewhere, MissedCall, MissedReason};
    use whatsapp_rust::waproto::protobuf::MessageField;
    use whatsapp_rust::waproto::whatsapp as wa;
    use whatsapp_rust::{ChatTheme, ChatWallpaper, MessageSecret, ScheduledRevealKey};

    const PHONE: &str = "1555550100000@s.whatsapp.net";
    const PRIVATE: &str = "77@lid";
    const GROUP: &str = "444@g.us";

    fn jid(text: &str) -> Jid {
        text.parse().unwrap()
    }

    fn at() -> Timestamp {
        time::from_secs(1_766_500_000).unwrap()
    }

    fn source(chat: &str, sender: &str, alt: Option<&str>) -> MessageSource {
        MessageSource {
            chat: jid(chat),
            sender: jid(sender),
            sender_alt: alt.map(jid),
            is_group: chat == GROUP,
            ..Default::default()
        }
    }

    fn inbound(source: MessageSource, message: wa::Message) -> InboundMessage {
        let mut info = MessageInfo { source, id: "M1".into(), timestamp: at(), ..Default::default() };
        info.push_name = "Ana".into();
        InboundMessage::builder().message(Arc::new(message)).info(Arc::new(info)).build()
    }

    fn said(text: &str) -> wa::Message {
        let mut message = wa::Message::default();
        message.conversation = Some(text.into());
        message
    }

    fn poll() -> wa::Message {
        let mut poll = wa::message::PollCreationMessage::default();
        (poll.name, poll.selectable_options_count) = (Some("Almoço?".into()), Some(1));
        for name in ["Pizza", "Massa"] {
            let mut option = wa::message::poll_creation_message::Option::default();
            option.option_name = Some(name.into());
            poll.options.push(option);
        }
        let mut context = wa::MessageContextInfo::default();
        context.message_secret = Some(vec![5; 32]);
        let mut message = wa::Message::default();
        message.poll_creation_message_v3 = MessageField::some(poll);
        message.message_context_info = MessageField::some(context);
        message
    }

    /// A vote for "Massa" in the poll P1 of the account, locked by the library with a fixed nonce so the file stays.
    fn vote() -> wa::Message {
        let mut choice = wa::message::PollVoteMessage::default();
        choice.selected_options = vec![poll::compute_option_hash("Massa").as_bytes().to_vec()];
        let secret = MessageSecret::try_from(&[5; 32][..]).unwrap();
        let (nonce, key) = ([3; 12], poll::derive_vote_encryption_key(&secret, "P1", "88@lid", PRIVATE).unwrap());
        let mut locked = vec![];
        aes_256_gcm_encrypt(
            key.as_bytes(),
            &nonce,
            format!("P1\0{PRIVATE}").as_bytes(),
            &choice.encode_to_vec(),
            &mut locked,
        )
        .unwrap();
        let ciphertext = poll::PollVoteCiphertext { enc_payload: &locked, enc_iv: &nonce };
        let opened = poll::decrypt_poll_vote_with_secret(ciphertext, &secret, "P1", "88@lid", PRIVATE).unwrap();
        assert_eq!(opened, choice.selected_options);

        let mut key = wa::MessageKey::default();
        (key.remote_jid, key.from_me, key.id) = (Some(GROUP.into()), Some(false), Some("P1".into()));
        key.participant = Some("88@lid".into());
        let mut sealed = wa::message::PollEncValue::default();
        (sealed.enc_payload, sealed.enc_iv) = (Some(locked), Some(nonce.to_vec()));
        let mut update = wa::message::PollUpdateMessage::default();
        update.poll_creation_message_key = MessageField::some(key);
        update.vote = MessageField::some(sealed);
        update.sender_timestamp_ms = Some(at().as_millis());
        let mut message = wa::Message::default();
        message.poll_update_message = MessageField::some(update);
        message
    }

    /// "Até amanhã" sealed with the key K1, the way the library opens it, with a fixed nonce so the file stays.
    fn scheduled() -> wa::Message {
        use whatsapp_rust::ScheduledMessage;
        use whatsapp_rust::waproto::whatsapp::message::conditional_reveal_message::ConditionalRevealMessageType;

        let mut locked = vec![];
        aes_256_gcm_encrypt(&[6; 32], &[4; 12], &[], &said("Até amanhã").encode_to_vec(), &mut locked).unwrap();
        let mut reveal = wa::message::ConditionalRevealMessage::default();
        (reveal.enc_payload, reveal.enc_iv) = (Some(locked), Some(vec![4; 12]));
        reveal.conditional_reveal_message_type = Some(ConditionalRevealMessageType::SCHEDULED_MESSAGE);
        reveal.reveal_key_id = Some("K1".into());
        let mut message = wa::Message::default();
        message.conditional_reveal_message = MessageField::some(reveal);
        let key = ScheduledRevealKey::from_bytes([6; 32]);
        let opened = ScheduledMessage::from_message(&message).unwrap().open(&key).unwrap();
        assert_eq!(opened.conversation.as_deref(), Some("Até amanhã"));
        message
    }

    fn receipt(kind: ReceiptType, from_me: bool) -> Event {
        let source = MessageSource { is_from_me: from_me, ..source(PHONE, PHONE, None) };
        Event::Receipt(
            Receipt::builder()
                .source(source)
                .message_ids(vec!["M1".into()])
                .timestamp(at())
                .r#type(kind)
                .offline(false)
                .build(),
        )
    }

    fn call(action: CallAction) -> Event {
        Event::IncomingCall(Box::new(
            IncomingCall::builder()
                .from(jid(PRIVATE))
                .stanza_id("S1".into())
                .timestamp(at())
                .offline(false)
                .action(action)
                .build(),
        ))
    }

    fn changed(action: Change) -> GroupUpdate {
        GroupUpdate::builder()
            .group_jid(jid(GROUP))
            .participant(jid("88@lid"))
            .participant_pn(jid(PHONE))
            .timestamp(at())
            .addressing_mode(AddressingMode::Lid)
            .action(Box::new(action))
            .build()
    }

    /// One example of everything the app reads, built with the types of the library.
    fn examples() -> Vec<Signal> {
        let mut history = wa::HistorySync::default();
        history.sync_type = wa::history_sync::HistorySyncType::RECENT;
        history.progress = Some(40);
        let mut conversation = wa::Conversation::default();
        conversation.id = PHONE.into();
        conversation.unread_count = Some(2);
        history.conversations.push(conversation);

        let mut mine = inbound(MessageSource { is_from_me: true, ..source(PRIVATE, "88@lid", None) }, said("eco"));
        Arc::make_mut(&mut mine.info).source.recipient_alt = Some(jid(PHONE));
        let mut signals = vec![
            message(&inbound(source(PRIVATE, PRIVATE, Some(PHONE)), said("Olá")), &[]),
            message(&inbound(source(GROUP, "77:3@lid", Some(PHONE)), said("no grupo")), &[]),
            message(&mine, &[]),
            message(&inbound(source(GROUP, PRIVATE, Some(PHONE)), poll()), &[]),
            message(&inbound(source(GROUP, PRIVATE, Some(PHONE)), vote()), &["88@lid".into()]),
            message(&inbound(source(PRIVATE, PRIVATE, Some(PHONE)), scheduled()), &[]),
            super::history(&history.encode_to_vec()),
            media_retry(PHONE, "M1", false, Some("/v/new")),
            media_retry(PHONE, "M1", false, None),
        ];

        let mut pin = wa::sync_action_value::PinAction::default();
        pin.pinned = Some(true);
        let mut mute = wa::sync_action_value::MuteAction::default();
        (mute.muted, mute.mute_end_timestamp) = (Some(true), Some(-1));
        let mut archive = wa::sync_action_value::ArchiveChatAction::default();
        archive.archived = Some(false);
        let mut unread = wa::sync_action_value::MarkChatAsReadAction::default();
        unread.read = Some(false);
        let mut star = wa::sync_action_value::StarAction::default();
        star.starred = Some(true);
        let mut sticker = wa::sync_action_value::StickerAction::default();
        (sticker.is_favorite, sticker.mimetype) = (Some(true), Some("image/webp".into()));
        (sticker.direct_path, sticker.media_key) = (Some("/v/sticker".into()), Some(vec![7; 32]));
        let mut label = wa::sync_action_value::LabelEditAction::default();
        (label.name, label.color) = (Some("Orçamento".into()), Some(3));
        let mut association = wa::sync_action_value::LabelAssociationAction::default();
        association.labeled = Some(true);
        let mut reply = wa::sync_action_value::QuickReplyAction::default();
        (reply.shortcut, reply.message) = (Some("oi".into()), Some("Olá, tudo bem?".into()));
        let sticker_hash = STANDARD.encode([9; 32]);
        let id = String::from("C1");
        let creator = jid(PRIVATE);
        let withheld = inbound(source(PRIVATE, PRIVATE, Some(PHONE)), wa::Message::default());
        let mut restriction = ReachoutTimelock::default();
        (restriction.is_active, restriction.enforcement_type) = (Some(true), Some("DEFAULT".into()));
        restriction.time_enforcement_ends = Some("1766500000".into());
        let theme = ChatThemeUpdate::builder()
            .chat(jid(GROUP))
            .sender(creator.clone())
            .message_id("M1".into())
            .timestamp(at())
            .clear_theme(false)
            .theme(
                ChatTheme::color_scheme("Royal-Blue@Tonal")
                    .with_wallpaper(ChatWallpaper::Stock { stock_image_id: "00002".into(), dim_level: Some(0.5) }),
            )
            .is_from_me(false)
            .build();
        let mut no_theme = theme.clone();
        (no_theme.clear_theme, no_theme.theme) = (true, None);
        let events = [
            Event::UndecryptableMessage(
                UndecryptableMessage::builder()
                    .info(withheld.info.clone())
                    .is_unavailable(true)
                    .unavailable_type(UnavailableType::ViewOnce)
                    .decrypt_fail_mode(DecryptFailMode::Show)
                    .build(),
            ),
            waiting(&withheld, DecryptFailMode::Show),
            receipt(ReceiptType::Delivered, false),
            receipt(ReceiptType::Read, false),
            receipt(ReceiptType::Played, false),
            receipt(ReceiptType::ReadSelf, true),
            Event::ChatPresence(
                ChatPresenceUpdate::builder()
                    .source(source(GROUP, PRIVATE, Some(PHONE)))
                    .state(ChatActivity::RecordingAudio)
                    .build(),
            ),
            Event::ChatPresence(
                ChatPresenceUpdate::builder().source(source(PHONE, PHONE, None)).state(ChatActivity::Idle).build(),
            ),
            Event::Presence(PresenceUpdate::builder().from(jid(PHONE)).status(PresenceStatus::Available).build()),
            Event::Presence(
                PresenceUpdate::builder().from(jid(PHONE)).status(PresenceStatus::Unavailable).last_seen(at()).build(),
            ),
            Event::PinUpdate(
                PinUpdate::builder()
                    .jid(jid(GROUP))
                    .timestamp(at())
                    .action(Box::new(pin))
                    .sync_origin(AppStateSyncOrigin::FullSync)
                    .build(),
            ),
            Event::MuteUpdate(
                MuteUpdate::builder()
                    .jid(jid(PHONE))
                    .timestamp(at())
                    .action(Box::new(mute))
                    .sync_origin(AppStateSyncOrigin::FullSync)
                    .build(),
            ),
            Event::ArchiveUpdate(
                ArchiveUpdate::builder()
                    .jid(jid(PHONE))
                    .timestamp(at())
                    .action(Box::new(archive))
                    .sync_origin(AppStateSyncOrigin::Incremental)
                    .build(),
            ),
            Event::MarkChatAsReadUpdate(
                MarkChatAsReadUpdate::builder()
                    .jid(jid(PHONE))
                    .timestamp(at())
                    .action(Box::new(unread))
                    .sync_origin(AppStateSyncOrigin::Incremental)
                    .build(),
            ),
            Event::StarUpdate(
                StarUpdate::builder()
                    .chat_jid(jid(PHONE))
                    .message_id("M1".into())
                    .from_me(false)
                    .timestamp(at())
                    .action(Box::new(star))
                    .sync_origin(AppStateSyncOrigin::FullSync)
                    .build(),
            ),
            Event::FavoriteStickerUpdate(
                FavoriteStickerUpdate::builder()
                    .filehash(sticker_hash.clone())
                    .timestamp(at())
                    .action(Box::new(sticker))
                    .sync_origin(AppStateSyncOrigin::FullSync)
                    .build(),
            ),
            Event::RemoveRecentStickerUpdate(
                RemoveRecentStickerUpdate::builder()
                    .filehash(sticker_hash)
                    .timestamp(at())
                    .action(Box::default())
                    .sync_origin(AppStateSyncOrigin::Incremental)
                    .build(),
            ),
            Event::DeleteMessageForMeUpdate(
                DeleteMessageForMeUpdate::builder()
                    .chat_jid(jid(PHONE))
                    .message_id("M1".into())
                    .from_me(false)
                    .timestamp(at())
                    .action(Box::default())
                    .sync_origin(AppStateSyncOrigin::Incremental)
                    .build(),
            ),
            Event::FavoritesUpdate(
                FavoritesUpdate::builder()
                    .timestamp(at())
                    .action(Box::new({
                        let mut fav = wa::sync_action_value::FavoritesAction::default();
                        let mut entry = wa::sync_action_value::favorites_action::Favorite::default();
                        entry.id = Some(GROUP.into());
                        fav.favorites.push(entry);
                        fav
                    }))
                    .sync_origin(AppStateSyncOrigin::Incremental)
                    .build(),
            ),
            Event::ClearChatUpdate(
                ClearChatUpdate::builder()
                    .jid(jid(PHONE))
                    .delete_starred(false)
                    .delete_media(true)
                    .timestamp(at())
                    .action(Box::default())
                    .sync_origin(AppStateSyncOrigin::Incremental)
                    .build(),
            ),
            Event::DeleteChatUpdate(
                DeleteChatUpdate::builder()
                    .jid(jid(PHONE))
                    .delete_media(true)
                    .timestamp(at())
                    .action(Box::default())
                    .sync_origin(AppStateSyncOrigin::Incremental)
                    .build(),
            ),
            Event::LockChatUpdate(
                LockChatUpdate::builder()
                    .jid(jid(PHONE))
                    .timestamp(at())
                    .action(Box::new({
                        let mut lock = wa::sync_action_value::LockChatAction::default();
                        lock.locked = Some(true);
                        lock
                    }))
                    .sync_origin(AppStateSyncOrigin::Incremental)
                    .build(),
            ),
            Event::UserStatusMuteUpdate(
                UserStatusMuteUpdate::builder()
                    .jid(jid(PHONE))
                    .muted(true)
                    .timestamp(at())
                    .action(Box::default())
                    .sync_origin(AppStateSyncOrigin::Incremental)
                    .build(),
            ),
            Event::DisableLinkPreviewsUpdate(
                DisableLinkPreviewsUpdate::builder()
                    .previews_disabled(true)
                    .timestamp(at())
                    .action(Box::default())
                    .sync_origin(AppStateSyncOrigin::Incremental)
                    .build(),
            ),
            Event::UnarchiveChatsSettingUpdate(
                UnarchiveChatsSettingUpdate::builder()
                    .unarchive_chats(false)
                    .timestamp(at())
                    .action(Box::default())
                    .sync_origin(AppStateSyncOrigin::Incremental)
                    .build(),
            ),
            call(CallAction::Offer {
                call_id: id.clone(),
                call_creator: creator.clone(),
                caller_pn: Some(jid(PHONE)),
                caller_country_code: None,
                device_class: None,
                joinable: false,
                is_video: true,
                audio: vec![],
                group_jid: None,
            }),
            Event::IncomingCall(Box::new(
                IncomingCall::builder()
                    .from(creator.clone())
                    .stanza_id("S2".into())
                    .timestamp(at())
                    .offline(false)
                    .is_lightweight(true)
                    .silence_reason("vc_init".into())
                    .action(CallAction::Offer {
                        call_id: "C4".into(),
                        call_creator: creator.clone(),
                        caller_pn: Some(jid(PHONE)),
                        caller_country_code: None,
                        device_class: None,
                        joinable: true,
                        is_video: false,
                        audio: vec![],
                        group_jid: Some(jid(GROUP)),
                    })
                    .build(),
            )),
            call(CallAction::Terminate {
                call_id: id.clone(),
                call_creator: creator.clone(),
                reason: None,
                duration: None,
                audio_duration: None,
            }),
            Event::MissedCall(MissedCall::new(jid(PHONE), "C2".into(), at(), MissedReason::Offline)),
            Event::CallEndedElsewhere(CallEndedElsewhere::new(
                jid(PHONE),
                "C3".into(),
                at(),
                ElsewhereOutcome::Rejected,
            )),
            Event::GroupUpdate(changed(
                Change::add()
                    .participants(vec![
                        GroupParticipantInfo::builder().jid(creator.clone()).phone_number(jid(PHONE)).build(),
                    ])
                    .build(),
            )),
            Event::GroupUpdate(changed(Change::description().id("D1".into()).description("Só avisos".into()).build())),
            Event::GroupUpdate(changed(Change::Announce)),
            Event::GroupUpdate(changed(Change::ephemeral().expiration(86_400).build())),
            Event::PictureUpdate(
                PictureUpdate::builder()
                    .jid(jid(GROUP))
                    .author(creator.clone())
                    .timestamp(at())
                    .removed(false)
                    .picture_id("5".into())
                    .build(),
            ),
            Event::UserAboutUpdate(
                UserAboutUpdate::builder().jid(jid(PHONE)).status("Ocupada".into()).timestamp(at()).build(),
            ),
            Event::LabelEditUpdate(
                LabelEditUpdate::builder()
                    .label_id("4".into())
                    .timestamp(at())
                    .action(Box::new(label))
                    .sync_origin(AppStateSyncOrigin::Incremental)
                    .build(),
            ),
            Event::LabelAssociationUpdate(
                LabelAssociationUpdate::builder()
                    .label_id("4".into())
                    .chat_jid(jid(PHONE))
                    .timestamp(at())
                    .action(Box::new(association.clone()))
                    .sync_origin(AppStateSyncOrigin::Incremental)
                    .build(),
            ),
            Event::MessageLabelAssociationUpdate(
                MessageLabelAssociationUpdate::builder()
                    .label_id("4".into())
                    .chat_jid(jid(PHONE))
                    .message_id("M1".into())
                    .timestamp(at())
                    .action(Box::new(association))
                    .sync_origin(AppStateSyncOrigin::Incremental)
                    .build(),
            ),
            Event::QuickReplyUpdate(
                QuickReplyUpdate::builder()
                    .id("1".into())
                    .timestamp(at())
                    .action(Box::new(reply))
                    .sync_origin(AppStateSyncOrigin::Incremental)
                    .build(),
            ),
            Event::Connected(Connected::builder().build()),
            Event::StreamReplaced(StreamReplaced::builder().build()),
            Event::TemporaryBan(Box::new(
                TemporaryBan::builder()
                    .code(TempBanReason::BlockedByUsers)
                    .expire(std::time::Duration::from_secs(3600))
                    .build(),
            )),
            Event::ReachoutTimelockUpdate(ReachoutTimelockUpdate::builder().state(restriction).build()),
            Event::ScheduledMessageRevealed(Box::new(
                ScheduledMessageRevealed::builder()
                    .reveal_key_id("K1".into())
                    .reveal_key(ScheduledRevealKey::from_bytes([6; 32]))
                    .chat(creator.clone())
                    .build(),
            )),
            Event::ScheduledMessagePosted(
                ScheduledMessagePosted::builder().reveal_key_id("K1".into()).status("SUCCESS".into()).build(),
            ),
            Event::ChatThemeUpdate(Box::new(theme)),
            Event::ChatThemeUpdate(Box::new(no_theme)),
            Event::AppStateSyncFailed(
                AppStateSyncFailed::builder()
                    .fatal(vec!["regular_low".into()])
                    .retryable(vec![])
                    .skipped(vec![])
                    .connected(true)
                    .build(),
            ),
            Event::CallLogHistory(
                CallLogHistory::builder()
                    .call_creator_jid(jid(PHONE))
                    .from_me(true)
                    .timestamp(at())
                    .record(Box::default())
                    .build(),
            ),
            Event::CallLogSync(
                CallLogSync::builder()
                    .call_creator_jid(jid(PHONE))
                    .call_id("C9".into())
                    .from_me(false)
                    .timestamp(at())
                    .record(Box::default())
                    .sync_origin(AppStateSyncOrigin::Incremental)
                    .build(),
            ),
            Event::ChatAssignmentUpdate(
                ChatAssignmentUpdate::builder()
                    .chat_jid(jid(PHONE))
                    .agent_id("A1".into())
                    .sync_origin(AppStateSyncOrigin::Incremental)
                    .build(),
            ),
            Event::ClientExpirationChanged(
                ClientExpirationChanged::builder()
                    .expires_at(1_766_500_000)
                    .version((2, 3000, 1))
                    .withdrawn(false)
                    .build(),
            ),
            Event::ClientOutdated(ClientOutdated::builder().build()),
            Event::CompanionCodeRequest(
                CompanionCodeRequest::builder()
                    .request_id(CompanionCodeRequestId::fresh())
                    .display("Desktop".into())
                    .timeout(std::time::Duration::from_secs(60))
                    .build(),
            ),
            Event::ConnectFailure(
                ConnectFailure::builder().reason(ConnectFailureReason::LoggedOut).message("unlinked".into()).build(),
            ),
            Event::ContactNumberChanged(
                ContactNumberChanged::builder()
                    .old_jid(jid(PHONE))
                    .new_jid(jid("1555550100001@s.whatsapp.net"))
                    .timestamp(at())
                    .build(),
            ),
            Event::ContactSyncRequested(ContactSyncRequested::builder().after(at()).timestamp(at()).build()),
            Event::ContactUpdated(ContactUpdated::builder().jid(jid(PHONE)).timestamp(at()).build()),
            Event::DeviceAgentUpdate(
                DeviceAgentUpdate::builder().agent_id("A1".into()).sync_origin(AppStateSyncOrigin::Incremental).build(),
            ),
            Event::DeviceListUpdate(
                DeviceListUpdate::builder()
                    .user(jid(PHONE))
                    .update_type(DeviceListUpdateType::Add)
                    .devices(vec![])
                    .build(),
            ),
            Event::DisappearingModeChanged(
                DisappearingModeChanged::builder().from(jid(PHONE)).duration(86_400).setting_timestamp(at()).build(),
            ),
            Event::FullHistorySyncOnDemandResponse(
                FullHistorySyncOnDemandResponse::builder().request_id("R1".into()).stanza_id("S1".into()).build(),
            ),
            Event::IdentityChange(IdentityChange::builder().user(jid(PHONE)).implicit(true).build()),
            Event::LabelSublistUpdate(
                LabelSublistUpdate::builder()
                    .predefined_id(1)
                    .chat_jid(jid(PHONE))
                    .change(LabelSublistChange::Upsert { sub_list_id: 2 })
                    .action_timestamp(at())
                    .sync_origin(AppStateSyncOrigin::Incremental)
                    .build(),
            ),
            Event::NewsletterLiveUpdate(
                NewsletterLiveUpdate::builder().newsletter_jid(jid("123@newsletter")).messages(vec![]).build(),
            ),
            Event::NoteEditUpdate(
                NoteEditUpdate::builder()
                    .id("N1".into())
                    .timestamp(at())
                    .action(Box::default())
                    .sync_origin(AppStateSyncOrigin::Incremental)
                    .build(),
            ),
            Event::OfflineSyncCompleted(OfflineSyncCompleted::builder().count(3).build()),
            Event::OfflineSyncInterrupted(OfflineSyncInterrupted::builder().total(5).delivered(2).build()),
            Event::OfflineSyncPreview(
                OfflineSyncPreview::builder()
                    .total(5)
                    .app_data_changes(1)
                    .messages(2)
                    .notifications(1)
                    .receipts(1)
                    .calls(0)
                    .statuses(0)
                    .build(),
            ),
            Event::OwnUsernameUpdate(OwnUsernameUpdate::builder().lid(jid(PRIVATE)).build()),
            Event::PairPasskeyConfirmation(
                PairPasskeyConfirmation::builder().code("123456".into()).skip_handoff_ux(false).build(),
            ),
            Event::PairPasskeyError(PairPasskeyError::builder().error("cancelled".into()).continuation(false).build()),
            Event::PairPasskeyRequest(PairPasskeyRequest::builder().request_options_json("{}".into()).build()),
            Event::PairingCodeRefresh(PairingCodeRefresh::builder().force_manual(true).build()),
            Event::RetiredPushNameUpdate(RetiredPushNameUpdate::builder().build()),
            Event::SelfPushNameUpdated(
                SelfPushNameUpdated::builder()
                    .from_server(true)
                    .old_name("Ana".into())
                    .new_name("Ana S.".into())
                    .build(),
            ),
            Event::StatusPrivacyUpdate(
                StatusPrivacyUpdate::builder()
                    .timestamp(at())
                    .action(Box::default())
                    .sync_origin(AppStateSyncOrigin::Incremental)
                    .build(),
            ),
            Event::StreamError(StreamError::builder().code("515".into()).build()),
            Event::UsernameDelete(UsernameDelete::builder().lid(jid(PRIVATE)).display_name("Ana".into()).build()),
            Event::UsernameSet(UsernameSet::builder().lid(jid(PRIVATE)).username("ana".into()).build()),
        ];
        signals.extend(events.iter().flat_map(translate));
        signals
    }

    /// The tests of the app read the same file. After changing the contract on purpose, write it again with
    /// `UPDATE_CONTRACT=1` and run the tests of both sides.
    #[test]
    fn the_events_are_the_ones_the_app_reads() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/contract/events.ndjson");
        let written: String =
            examples().iter().map(|x| format!("{}\n", json!({ "type": x.kind, "data": x.data }))).collect();
        if std::env::var_os("UPDATE_CONTRACT").is_some() {
            std::fs::write(path, &written).unwrap();
        }
        let expected = std::fs::read_to_string(path).unwrap().replace("\r\n", "\n");
        for (written, expected) in written.lines().zip(expected.lines()) {
            assert_eq!(written, expected);
        }
        assert_eq!(written.lines().count(), expected.lines().count());
    }

    fn waiting(message: &InboundMessage, mode: DecryptFailMode) -> Event {
        Event::UndecryptableMessage(
            UndecryptableMessage::builder()
                .info(message.info.clone())
                .is_unavailable(false)
                .unavailable_type(UnavailableType::Unknown)
                .decrypt_fail_mode(mode)
                .build(),
        )
    }

    #[test]
    fn a_message_that_could_not_be_opened_is_told_unless_whatsapp_hides_it() {
        let message = inbound(source(PRIVATE, PRIVATE, Some(PHONE)), wa::Message::default());
        let told: Vec<_> = translate(&waiting(&message, DecryptFailMode::Show)).iter().map(|x| x.kind).collect();
        assert_eq!(told, ["Undecryptable"]);
        assert_eq!(translate(&waiting(&message, DecryptFailMode::Hide)), []);
        let channel = inbound(source("120363000000000000@newsletter", PRIVATE, None), wa::Message::default());
        assert_eq!(translate(&waiting(&channel, DecryptFailMode::Show)), []);
    }

    #[test]
    fn a_message_already_stored_by_the_hook_is_not_sent_again() {
        let batch = |committed| {
            Event::Messages(
                MessageBatch::builder()
                    .messages(vec![inbound(source(PHONE, PHONE, None), said("oi"))].into())
                    .origin(BatchOrigin::Live)
                    .hook_committed(committed)
                    .build(),
            )
        };
        assert_eq!(translate(&batch(true)), []);
        assert_eq!(translate(&batch(false)).len(), 1);
    }

    #[test]
    fn a_sender_is_known_by_the_number_and_by_the_private_id() {
        let names = sender_names(&inbound(source(GROUP, "77:3@lid", Some(PHONE)), said("oi")));
        let found: Vec<_> = names.iter().map(|x| (x.jid.as_str(), x.push_name.as_deref())).collect();
        assert_eq!(found, [(PRIVATE, Some("Ana")), (PHONE, Some("Ana"))]);
        let mine = MessageSource { is_from_me: true, ..source(PHONE, PHONE, None) };
        assert_eq!(sender_names(&inbound(mine, said("oi"))), []);
    }

    #[test]
    fn a_saved_contact_is_named_under_every_id() {
        let mut action = wa::sync_action_value::ContactAction::default();
        action.full_name = Some("Ana Souza".into());
        action.lid_jid = Some(PRIVATE.into());
        let event = Event::ContactUpdate(
            ContactUpdate::builder()
                .jid(jid(PHONE))
                .timestamp(at())
                .action(Box::new(action))
                .sync_origin(AppStateSyncOrigin::FullSync)
                .build(),
        );
        let names = contact_names(&event);
        let found: Vec<_> = names.iter().map(|x| (x.jid.as_str(), x.full_name.as_deref())).collect();
        assert_eq!(found, [(PHONE, Some("Ana Souza")), (PRIVATE, Some("Ana Souza"))]);
    }
}
