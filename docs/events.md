# Events

`WhatsAppClient.ListenAsync` gives each event with its `Type` and its `Data`. The common ones have a method that reads them; for the others, read the fields of `Data`. A field with a protobuf is read with `GetProtobuf`.

| Type | When | Read with |
| --- | --- | --- |
| `Message` | A message was received, or sent by another device of the account | `GetMessage()` |
| `HistorySync` | The phone sent a part of the old conversations | `GetHistory()` |
| `ViewOnce` | A message that opens once arrived. WhatsApp only gives its content to the phone | `Info` |
| `Undecryptable` | A message arrived that could not be opened yet. The bridge asks for it again, and it comes as a `Message` with the same ID when that works | `Info` |
| `Receipt` | Messages were delivered, read or played | `GetReceipt()` |
| `Presence` | Someone followed with `SubscribePresenceAsync` came online or left | `GetPresence()` |
| `ChatPresence` | Someone types, records or stopped | `GetChatPresence()` |
| `CallOffer`, `CallOfferNotice` | A call started to ring; the second one is of a group | `GetCall()` |
| `CallAccept`, `CallReject`, `CallTerminate` | A call was answered, declined or ended | `GetCall()` |
| `MediaRetry` | The phone answered `RequestMediaAsync` | `GetMediaRetry()` |
| `Pin`, `Mute`, `Archive`, `MarkChatAsRead` | The setting of a chat changed | `JID`, `Timestamp`, and `Action` as `SyncActionValue.Types.PinAction` and the like |
| `Group` | People entered or left a group, or its name or settings changed | `GetGroupChange()` |
| `Picture`, `About` | Someone changed the picture or the about text | `JID`, `Timestamp`, and `By`, `PictureID` and `Removed` or `Text` |
| `Label`, `Labeled` | A label changed, or was put on a chat or a message | `ID` and `Action` as `SyncActionValue.Types.LabelEditAction`; `LabelID`, `ChatJID`, `MessageID`, `On` |
| `QuickReply` | A quick reply changed | `ID` and `Action` as `SyncActionValue.Types.QuickReplyAction` |
| `Connection` | The session connected or lost the connection, which it opens again by itself | `IsConnected` |
| `LoggedOut` | The phone removed this device | no fields |
| `Replaced` | Another copy of the session took over | no fields |
| `TemporaryBan` | WhatsApp suspended the account for a while | `Reason`, `Seconds` |
| `Restriction` | WhatsApp began or stopped to keep the account from starting chats | `GetRestriction()` |
| `ScheduledRevealed` | The time of a scheduled message came. The message arrived before, as a `Message` with a `ScheduledKeyId` | `GetScheduledKey()`, to give to `IncomingMessage.Open` |
| `ScheduledPosted` | WhatsApp posted a message scheduled by the account, or could not | `KeyID`, `WasPosted`, `Status` |
| `Theme` | Someone changed the look of a chat for everyone in it | `JID`, `By`, `IsFromMe`, `Timestamp`, `Removed`, and `Theme` as `Message.Types.ChatThemeSetting`, null when removed |
| `Star` | A message was starred or not | `ChatJID`, `MessageID`, `IsFromMe`, `Timestamp`, `Action` |
| `DeleteForMe` | A message was deleted only for this account | `ChatJID`, `MessageID`, `IsFromMe`, `Timestamp` |
| `Favorites` | The account's favorite chats list changed | `Chats`, `Timestamp` |
| `ClearChat` | A chat was cleared on another device | `JID`, `DeleteStarred`, `DeleteMedia`, `Timestamp` |
| `DeleteChat` | A chat was deleted on another device | `JID`, `DeleteMedia`, `Timestamp` |
| `LockChat` | A chat was moved into or out of locked chats | `JID`, `Locked`, `Timestamp` |
| `StatusMute` | Status updates from a contact were muted or unmuted | `JID`, `Muted`, `Timestamp` |
| `LinkPreviews` | The account's link previews setting changed | `Disabled`, `Timestamp` |
| `KeepArchived` | The account's keep-chats-archived setting changed | `Keep`, `Timestamp` |
| `FavoriteSticker`, `ForgetSticker` | A sticker became a favorite or not, or left the recent ones | `FileHash`, `Timestamp`, and `Action` for the first |
| `Contact`, `PushName`, `BusinessName` | Names changed: read them with `GetContactsAsync` | no fields |
| `AppStateSyncError` | A collection of settings did not sync | `Name`, `Error` |
| `CallLogHistory`, `CallLogSync` | Call history record from pairing or live app-state sync | `CallCreator`, `FromMe`, `Timestamp`, `Record` as `CallLogRecord` |
| `ChatAssignment`, `DeviceAgent` | Business chat assignment or agent roster changed | `ChatJID`, `AgentID`, `Agent` |
| `ClientExpiration`, `ClientOutdated` | Server announced build expiration or rejected an outdated client | `ExpiresAt`, `Version`, `Withdrawn` |
| `CompanionCodeRequest` | Companion requested primary approval for a pairing code | `Platform`, `Display`, `TimeoutSeconds` |
| `ConnectFailure`, `StreamError` | Connection failed or server sent a stream error | `Reason`, `Message`, `Code` |
| `ContactNumberChanged`, `ContactSyncRequested`, `ContactUpdated` | Contact changed phone number, requested re-sync, or updated profile | `OldJID`, `NewJID`, `JID`, `After`, `Timestamp` |
| `DeviceList`, `IdentityChange` | A contact's devices or Signal identity key changed | `User`, `LidUser`, `UpdateType`, `Devices`, `Implicit` |
| `DisappearingMode` | A contact changed their default disappearing messages timer | `From`, `Duration`, `Timestamp` |
| `FullHistoryResponse` | Primary device answered an on-demand full history sync request | `RequestID`, `StanzaID`, `ResponseCode` |
| `LabelSublist` | Predefined label sublist membership changed | `PredefinedID`, `ChatJID`, `Change`, `Timestamp` |
| `NewsletterLive` | Live reactions/votes update for a newsletter channel | `NewsletterJID`, `Messages` |
| `NoteEdit` | Private chat note changed | `ID`, `Timestamp`, `Action` as `SyncActionValue.Types.NoteEditAction` |
| `OfflineSyncPreview`, `OfflineSyncCompleted`, `OfflineSyncInterrupted` | Offline backlog drain started, completed, or interrupted | `Total`, `Count`, `Delivered` |
| `OwnUsername`, `UsernameSet`, `UsernameDelete` | Own or contact Meta username changed or removed | `LID`, `Username`, `DisplayName`, `Info` |
| `PairPasskeyRequest`, `PairPasskeyConfirmation`, `PairPasskeyError` | Passkey pairing request, confirmation code, or error | `RequestOptionsJson`, `Code`, `SkipHandoffUx`, `Error` |
| `PairingCodeRefresh` | Phone-number pairing code should be regenerated | `ForceManual` |
| `RetiredPushName`, `SelfPushName` | Own push name changed or retired | `FromServer`, `OldName`, `NewName` |
| `StatusPrivacy` | Account's status update audience changed | `Timestamp`, `Action` as `SyncActionValue.Types.StatusPrivacyAction` |

An event stays in the bridge until the handler finishes with it. If the handler throws, or takes more than two minutes, the event is offered again after 2 and after 10 seconds. A message is only confirmed to WhatsApp when it is handled, so WhatsApp sends again what was missed. `Presence` and `ChatPresence` are of the moment and are not kept while nobody listens.

[bridge/contract/events.ndjson](../bridge/contract/events.ndjson) has examples of the events. The tests of the bridge write it and those of the client read it.
