using System.Text.Json;
using System.Text.Json.Serialization;

namespace WhatsAppRust.NET;

internal sealed record EventFrame(uint HandlerId, ulong Sequence, string? Type, JsonElement Data);
internal sealed record EventResult(uint HandlerId, ulong Sequence, bool Success);
internal sealed record SendRequest(string Recipient, byte[] Message, SendOptions Options);
internal sealed record SendOptions(string? Id, bool Forward);
internal sealed record ReadRequest(string ChatJid, string SenderJid, IReadOnlyList<string> Ids, [property: JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)] ReceiptVisibility? Visibility = null);
internal sealed record HistoryRequest(string ChatJid, string Id, bool IsFromMe, DateTimeOffset Timestamp, int Count, [property: JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)] string? RequestId = null);
internal sealed record VoteRequest(string ChatJid, string Id, string? CreatorJid, byte[] Secret, IReadOnlyList<string> Options);
internal sealed record DownloadRequest(string ProtobufType, byte[] Protobuf);
internal sealed record MediaRetryRequest(string ChatJid, string? SenderJid, bool IsFromMe, string Id, byte[] MediaKey);
internal sealed record MediaRetryManyRequest(IReadOnlyList<MediaRetryRequest> Requests);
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
internal sealed record PeopleListRequest(IReadOnlyList<string> Participants);
internal sealed record JoinGroupV4Request(string GroupJid, string Code, long Expiration, string AdminJid);
internal sealed record GroupPicturesBatchRequest(IReadOnlyList<string> Jids, bool Preview);
internal sealed record ReportGroupMessagesRequest(string Jid, IReadOnlyList<string> MessageIds);
internal sealed record MemberLabelRequest(string Jid, string Label);
internal sealed record AddParticipantsWithHistoryRequest(IReadOnlyList<string> Participants, IReadOnlyList<string> OptedInReceivers, IReadOnlyList<string> HistoryMessages);
internal sealed record ShareGroupHistoryRequest(IReadOnlyList<string> Receivers, IReadOnlyList<string> HistoryMessages);
internal sealed record AppStateRequest(string Type, IReadOnlyList<AppStateChange> Mutations);
internal sealed record CollectionRequest(string Name, bool FullSync);
internal sealed record RejectCallRequest(string CallerJid, string CallId);
internal sealed record CallLinkRequest(bool Video);
internal sealed record CallIdRequest(string CallId);
internal sealed record WaitingUserRequest(string CallId, string CallCreator, string UserJid);
internal sealed record CallRefRequest(string CallId, string CallCreator);
internal sealed record CallApprovalRequest(string CallId, string CallCreator, bool Enabled);
internal sealed record AnnounceMutedRequest(string CallId, string Peer, string CallCreator, bool Muted);
internal sealed record HandRaisedRequest(string CallId, string CallCreator, bool Raised);
internal sealed record ScreenShareRequest(string CallId, string CallCreator, bool Started, uint? ScreenShareId);
internal sealed record TerminateCallRequest(string CallId, string Peer, string CallCreator);
internal sealed record JoinCallLinkRequest(string TokenOrUrl, bool Video);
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
internal sealed record CreateSubgroupRequest(string CommunityJid, string Name, IReadOnlyList<string> Participants, bool Hidden);
internal sealed record LinkSubgroupsRequest(string CommunityJid, IReadOnlyList<string> Subgroups);
internal sealed record UnlinkSubgroupsRequest(string CommunityJid, IReadOnlyList<string> Subgroups, bool RemoveOrphanMembers);
internal sealed record RemoveCommunityParticipantsRequest(string CommunityJid, IReadOnlyList<string> Participants);
internal sealed record CreateNewsletterRequest(string Name, string? Description);
internal sealed record UpdateNewsletterRequest(string? Name, string? Description);
internal sealed record NewsletterUserRequest(string NewsletterJid, string UserJid);
internal sealed record NewsletterPollRequest(string Jid, string Question, IReadOnlyList<string> Options, uint SelectableCount);
internal sealed record NewsletterPollVoteRequest(string Jid, ulong ServerId, IReadOnlyList<string> Options);
internal sealed record NewsletterReactionRequest(string Jid, ulong ServerId, string Reaction);
internal sealed record EditNewsletterMessageRequest(string Jid, string MessageId, byte[] Message);
internal sealed record CoverPhotoRequest(string Id, string Token, long Timestamp);
internal sealed record AssignChatRequest(string Jid, string AgentId);
internal sealed record CommentTextRequest(string ChatJid, string Id, bool IsFromMe, string? ParticipantJid, string Text);
internal sealed record CommentRawRequest(string ChatJid, string Id, bool IsFromMe, string? ParticipantJid, byte[] Message);
internal sealed record CreateEventRequest(string ChatJid, string Name, string? Description, long? StartTime, long? EndTime, string? JoinLink, bool? IsScheduledCall, bool? ExtraGuestsAllowed);
internal sealed record RespondEventRequest(string ChatJid, string EventId, string? CreatorJid, byte[] Secret, EventResponse Response, int? ExtraGuestCount);
internal sealed record PasskeyResponseRequest(string AssertionJson, byte[] CredentialId);
internal sealed record EditEncryptedRequest(string Recipient, string OriginalId, byte[] Secret, byte[] Message);
internal sealed record KeepMessageRequest(string ChatJid, string Id, bool IsFromMe, string? ParticipantJid, bool Keep);
internal sealed record GeneratePreviewRequest(string Url, ulong? TimeoutSeconds, bool? IncludeHqThumbnail, bool? MinimalFallback);
internal sealed record TextWithPreviewRequest(string Recipient, string Text, ulong? TimeoutSeconds, bool? IncludeHqThumbnail, bool? MinimalFallback);
internal sealed record FullHistorySyncRequest(ulong? FromTimestamp, uint? DurationDays, string? RequestId);
internal sealed record DisallowedListRequest(string Category, string Dhash, IReadOnlyList<DisallowedListUserEntry> Users);
internal sealed record ReachabilityResponse(ReachabilityState State);
internal sealed record ReconnectRequest(bool Immediately);
internal sealed record SessionOptionsRequest(bool? ForceActiveDeliveryReceipts, bool? SkipHistorySync);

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
[JsonSerializable(typeof(Dictionary<string, Group>))]
[JsonSerializable(typeof(Dictionary<string, uint>))]
[JsonSerializable(typeof(Dictionary<string, ulong>))]
[JsonSerializable(typeof(Picture))]
[JsonSerializable(typeof(Account))]
[JsonSerializable(typeof(BlockedPerson[]))]
[JsonSerializable(typeof(Group[]))]
[JsonSerializable(typeof(GroupParticipant[]))]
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
[JsonSerializable(typeof(MediaRetryManyRequest))]
[JsonSerializable(typeof(MediaRetryOutcome[]))]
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
[JsonSerializable(typeof(PeopleListRequest))]
[JsonSerializable(typeof(JoinGroupV4Request))]
[JsonSerializable(typeof(GroupPicturesBatchRequest))]
[JsonSerializable(typeof(GroupProfilePicture[]))]
[JsonSerializable(typeof(GroupMetadataLookup[]))]
[JsonSerializable(typeof(GroupOverviewLookup[]))]
[JsonSerializable(typeof(GroupRoutingInfo))]
[JsonSerializable(typeof(ReportedGroupMessages))]
[JsonSerializable(typeof(ReportGroupMessagesRequest))]
[JsonSerializable(typeof(MemberLabelRequest))]
[JsonSerializable(typeof(AddParticipantsWithHistoryRequest))]
[JsonSerializable(typeof(GroupHistoryAddResult))]
[JsonSerializable(typeof(ShareGroupHistoryRequest))]
[JsonSerializable(typeof(GroupHistoryShareOutcome))]
[JsonSerializable(typeof(AppStateRequest))]
[JsonSerializable(typeof(CollectionRequest))]
[JsonSerializable(typeof(RejectCallRequest))]
[JsonSerializable(typeof(CallLinkRequest))]
[JsonSerializable(typeof(CallIdRequest))]
[JsonSerializable(typeof(WaitingUserRequest))]
[JsonSerializable(typeof(CallRefRequest))]
[JsonSerializable(typeof(CallApprovalRequest))]
[JsonSerializable(typeof(AnnounceMutedRequest))]
[JsonSerializable(typeof(HandRaisedRequest))]
[JsonSerializable(typeof(ScreenShareRequest))]
[JsonSerializable(typeof(TerminateCallRequest))]
[JsonSerializable(typeof(JoinCallLinkRequest))]
[JsonSerializable(typeof(CallLinkPreview))]
[JsonSerializable(typeof(CallLinkJoin))]
[JsonSerializable(typeof(GroupCallLobby))]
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
[JsonSerializable(typeof(FullChatLabel[]))]
[JsonSerializable(typeof(FullChatLabelInput))]
[JsonSerializable(typeof(LabelsRebuildResult))]
[JsonSerializable(typeof(QuickReplyRequest))]
[JsonSerializable(typeof(BusinessProfile))]
[JsonSerializable(typeof(CatalogPage))]
[JsonSerializable(typeof(BusinessCollectionsPage))]
[JsonSerializable(typeof(BusinessOrder))]
[JsonSerializable(typeof(BusinessProfileUpdate))]
[JsonSerializable(typeof(CoverPhotoRequest))]
[JsonSerializable(typeof(ChatAssignmentsReadiness))]
[JsonSerializable(typeof(AgentsSnapshot))]
[JsonSerializable(typeof(AssignedAgentSnapshot))]
[JsonSerializable(typeof(AssignedChatsSnapshot))]
[JsonSerializable(typeof(AssignChatRequest))]
[JsonSerializable(typeof(BotList))]
[JsonSerializable(typeof(HatchBotProfile))]
[JsonSerializable(typeof(OwnUsername))]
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
[JsonSerializable(typeof(CreateSubgroupRequest))]
[JsonSerializable(typeof(LinkSubgroupsRequest))]
[JsonSerializable(typeof(UnlinkSubgroupsRequest))]
[JsonSerializable(typeof(RemoveCommunityParticipantsRequest))]
[JsonSerializable(typeof(CommunityOverview[]))]
[JsonSerializable(typeof(CommunitySubgroup[]))]
[JsonSerializable(typeof(SubgroupLinkResult))]
[JsonSerializable(typeof(CreateNewsletterRequest))]
[JsonSerializable(typeof(UpdateNewsletterRequest))]
[JsonSerializable(typeof(NewsletterUserRequest))]
[JsonSerializable(typeof(NewsletterPollRequest))]
[JsonSerializable(typeof(NewsletterPollVoteRequest))]
[JsonSerializable(typeof(NewsletterReactionRequest))]
[JsonSerializable(typeof(EditNewsletterMessageRequest))]
[JsonSerializable(typeof(NewsletterMetadata))]
[JsonSerializable(typeof(NewsletterMetadata[]))]
[JsonSerializable(typeof(NewsletterMessage[]))]
[JsonSerializable(typeof(NewsletterFollower[]))]
[JsonSerializable(typeof(NewsletterAdminInfo))]
[JsonSerializable(typeof(NewsletterMyAddOn[]))]
[JsonSerializable(typeof(NewsletterLiveSubscription))]
[JsonSerializable(typeof(MessageIdResult))]
[JsonSerializable(typeof(CommentTextRequest))]
[JsonSerializable(typeof(CommentRawRequest))]
[JsonSerializable(typeof(CreateEventRequest))]
[JsonSerializable(typeof(CreatedEvent))]
[JsonSerializable(typeof(RespondEventRequest))]
[JsonSerializable(typeof(PasskeyResponseRequest))]
[JsonSerializable(typeof(EditEncryptedRequest))]
[JsonSerializable(typeof(KeepMessageRequest))]
[JsonSerializable(typeof(GeneratePreviewRequest))]
[JsonSerializable(typeof(LinkPreview))]
[JsonSerializable(typeof(TextWithPreviewRequest))]
[JsonSerializable(typeof(StickerPack))]
[JsonSerializable(typeof(FullHistorySyncRequest))]
[JsonSerializable(typeof(FullHistorySyncResult))]
[JsonSerializable(typeof(DisallowedListRequest))]
[JsonSerializable(typeof(DisallowedListResult))]
[JsonSerializable(typeof(SpamReportRequest))]
[JsonSerializable(typeof(SpamReportResult))]
[JsonSerializable(typeof(MemoryCollection))]
[JsonSerializable(typeof(SubsystemMemory))]
[JsonSerializable(typeof(MemoryReport))]
[JsonSerializable(typeof(StorageResourceReport))]
[JsonSerializable(typeof(TransportResourceReport))]
[JsonSerializable(typeof(HttpResourceReport))]
[JsonSerializable(typeof(ResourceReport))]
[JsonSerializable(typeof(SessionHealth))]
[JsonSerializable(typeof(ClientStats))]
[JsonSerializable(typeof(ReachabilityResponse))]
[JsonSerializable(typeof(ReconnectRequest))]
[JsonSerializable(typeof(SessionOptionsRequest))]
[JsonSerializable(typeof(string[]))]
[JsonSerializable(typeof(Dictionary<string, string[]>))]
internal sealed partial class WireJson : JsonSerializerContext;
