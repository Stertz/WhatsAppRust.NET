using System.Text.Json;
using System.Text.Json.Serialization;

namespace WhatsAppRust.NET;

internal sealed record EventFrame(uint HandlerId, ulong Sequence, string? Type, JsonElement Data);
internal sealed record EventResult(uint HandlerId, ulong Sequence, bool Success);
internal sealed record SendRequest(string Recipient, byte[] Message, SendOptions Options);
internal sealed record SendOptions(string? Id, bool Forward);
internal sealed record ReadRequest(string ChatJid, string SenderJid, IReadOnlyList<string> Ids);
internal sealed record HistoryRequest(string ChatJid, string Id, bool IsFromMe, DateTimeOffset Timestamp, int Count);
internal sealed record VoteRequest(string ChatJid, string Id, string? CreatorJid, byte[] Secret, IReadOnlyList<string> Options);
internal sealed record DownloadRequest(string ProtobufType, byte[] Protobuf);
internal sealed record MediaRetryRequest(string ChatJid, string? SenderJid, bool IsFromMe, string Id, byte[] MediaKey);
internal sealed record PhonesRequest(IReadOnlyList<string> Phones);
internal sealed record UsersRequest(IReadOnlyList<string> Jids);
internal sealed record PictureRequest(string Jid, bool Preview);
internal sealed record JidRequest(string Jid);
internal sealed record PresenceRequest(string State);
internal sealed record TypingRequest(string ChatJid, string State, string Media);
internal sealed record PrivacyRequest(string Category, string Value);
internal sealed record BlockRequest(string Jid, bool Blocked);
internal sealed record CreateGroupRequest(string Name, IReadOnlyList<string> Participants);
internal sealed record ParticipantsRequest(IReadOnlyList<string> Participants, string Action);
internal sealed record AppStateRequest(string Type, IReadOnlyList<AppStateChange> Mutations);
internal sealed record CollectionRequest(string Name, bool FullSync);
internal sealed record RejectCallRequest(string CallerJid, string CallId);
internal sealed record CallLinkRequest(bool Video);
internal sealed record ScheduleRequest(string Recipient, byte[] Message, long SendAt);
internal sealed record Scheduled(string Id, string KeyId, byte[] Key, bool IsConfirmed);
internal sealed record CancelScheduledRequest(string ChatJid, string Id, string KeyId);
internal sealed record OpenVoteRequest(string PollId, string? CreatorJid, string VoterJid, byte[] Secret, byte[] Payload, byte[] Iv);
internal sealed record JoinRequest(string Code);
internal sealed record MembershipAnswer(IReadOnlyList<string> Participants, bool Approve);
internal sealed record TextRequest(string Text);
internal sealed record SecondsRequest(uint Seconds);
internal sealed record ContactRequest(string Jid, string FullName, string? FirstName, bool OnPhone);
internal sealed record LabelRequest(string Id, string Name, int Color);
internal sealed record UseLabelRequest(string Id, string ChatJid, string? MessageId, bool On);
internal sealed record QuickReplyRequest(string Id, string Shortcut, string Message, IReadOnlyList<string> Keywords);
internal sealed record TextStatusRequest(string? Text, string? Emoji, ulong? ExpiresInSeconds);
internal sealed record LinkPreviewsState(bool? Disabled);
internal sealed record LinkPreviewsRequest(bool Disabled);
internal sealed record KeepArchivedRequest(bool Keep);
internal sealed record FavoritesRequest(IReadOnlyList<string> Chats);
internal sealed record ClearChatRequest(string Jid, bool DeleteStarred, bool DeleteMedia);
internal sealed record DeleteChatRequest(string Jid, bool DeleteMedia);
internal sealed record LockChatRequest(string Jid, bool Locked);
internal sealed record MuteStatusRequest(string Jid, bool Muted);
internal sealed record UsernameQueryRequest(string Username, string? Key);
internal sealed record EncryptedVoteRequest(string VoterJid, byte[] Payload, byte[] Iv);
internal sealed record AggregateVotesRequest(string PollId, string? CreatorJid, byte[] Secret, IReadOnlyList<string> Options, IReadOnlyList<EncryptedVoteRequest> Votes);
internal sealed record JoinSubgroupRequest(string CommunityJid, string SubgroupJid, string Kind);
internal sealed record SubgroupSuggestionsRequest(string Jid, bool Enabled);

// The requests and answers are in camel case and the events in Pascal case, as WhatsApp clients name them.
[JsonSourceGenerationOptions(JsonSerializerDefaults.Web, UseStringEnumConverter = true)]
[JsonSerializable(typeof(ConnectionStatus))]
[JsonSerializable(typeof(PairingUpdate))]
[JsonSerializable(typeof(SentMessage))]
[JsonSerializable(typeof(StatusAudience))]
[JsonSerializable(typeof(UploadedMedia))]
[JsonSerializable(typeof(Contact[]))]
[JsonSerializable(typeof(PhoneNumber[]))]
[JsonSerializable(typeof(Dictionary<string, UserInfo>))]
[JsonSerializable(typeof(Dictionary<string, string>))]
[JsonSerializable(typeof(Picture))]
[JsonSerializable(typeof(Account))]
[JsonSerializable(typeof(BlockedPerson[]))]
[JsonSerializable(typeof(Group[]))]
[JsonSerializable(typeof(ParticipantChange[]))]
[JsonSerializable(typeof(MessageInfo))]
[JsonSerializable(typeof(Receipt))]
[JsonSerializable(typeof(Presence))]
[JsonSerializable(typeof(ChatPresence))]
[JsonSerializable(typeof(CallSignal))]
[JsonSerializable(typeof(MediaRetry))]
[JsonSerializable(typeof(EventFrame))]
[JsonSerializable(typeof(EventResult))]
[JsonSerializable(typeof(SendRequest))]
[JsonSerializable(typeof(ReadRequest))]
[JsonSerializable(typeof(HistoryRequest))]
[JsonSerializable(typeof(VoteRequest))]
[JsonSerializable(typeof(DownloadRequest))]
[JsonSerializable(typeof(MediaRetryRequest))]
[JsonSerializable(typeof(PhonesRequest))]
[JsonSerializable(typeof(UsersRequest))]
[JsonSerializable(typeof(PictureRequest))]
[JsonSerializable(typeof(JidRequest))]
[JsonSerializable(typeof(PresenceRequest))]
[JsonSerializable(typeof(TypingRequest))]
[JsonSerializable(typeof(PrivacyRequest))]
[JsonSerializable(typeof(BlockRequest))]
[JsonSerializable(typeof(CreateGroupRequest))]
[JsonSerializable(typeof(ParticipantsRequest))]
[JsonSerializable(typeof(AppStateRequest))]
[JsonSerializable(typeof(CollectionRequest))]
[JsonSerializable(typeof(RejectCallRequest))]
[JsonSerializable(typeof(CallLinkRequest))]
[JsonSerializable(typeof(ScheduleRequest))]
[JsonSerializable(typeof(Scheduled))]
[JsonSerializable(typeof(CancelScheduledRequest))]
[JsonSerializable(typeof(ScheduledKey))]
[JsonSerializable(typeof(AccountRestriction))]
[JsonSerializable(typeof(NewChatLimit))]
[JsonSerializable(typeof(OpenVoteRequest))]
[JsonSerializable(typeof(byte[][]))]
[JsonSerializable(typeof(JoinRequest))]
[JsonSerializable(typeof(JoinedGroup))]
[JsonSerializable(typeof(GroupSettings))]
[JsonSerializable(typeof(GroupChange))]
[JsonSerializable(typeof(MembershipRequest[]))]
[JsonSerializable(typeof(MembershipAnswer))]
[JsonSerializable(typeof(TextRequest))]
[JsonSerializable(typeof(SecondsRequest))]
[JsonSerializable(typeof(Profile))]
[JsonSerializable(typeof(ContactRequest))]
[JsonSerializable(typeof(LabelRequest))]
[JsonSerializable(typeof(UseLabelRequest))]
[JsonSerializable(typeof(ChatLabel[]))]
[JsonSerializable(typeof(QuickReplyRequest))]
[JsonSerializable(typeof(BusinessProfile))]
[JsonSerializable(typeof(CatalogPage))]
[JsonSerializable(typeof(TextStatusRequest))]
[JsonSerializable(typeof(LinkPreviewsState))]
[JsonSerializable(typeof(LinkPreviewsRequest))]
[JsonSerializable(typeof(KeepArchivedRequest))]
[JsonSerializable(typeof(FavoritesRequest))]
[JsonSerializable(typeof(ClearChatRequest))]
[JsonSerializable(typeof(DeleteChatRequest))]
[JsonSerializable(typeof(LockChatRequest))]
[JsonSerializable(typeof(MuteStatusRequest))]
[JsonSerializable(typeof(UsernameQueryRequest))]
[JsonSerializable(typeof(UsernameLookupResult))]
[JsonSerializable(typeof(AggregateVotesRequest))]
[JsonSerializable(typeof(PollOptionVotes[]))]
[JsonSerializable(typeof(JoinSubgroupRequest))]
[JsonSerializable(typeof(SubgroupSuggestionsRequest))]
[JsonSerializable(typeof(string[]))]
[JsonSerializable(typeof(Dictionary<string, string[]>))]
internal sealed partial class WireJson : JsonSerializerContext;
