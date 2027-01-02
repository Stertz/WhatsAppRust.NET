using System.Text.Json.Serialization;

namespace WhatsAppRust.NET;

public sealed record ConnectionStatus(bool IsPaired, bool IsConnected, bool IsLoggedIn);

public enum PairingState
{
    [JsonStringEnumMemberName("code")] Code,
    [JsonStringEnumMemberName("success")] Success,
    [JsonStringEnumMemberName("timeout")] Timeout,
    [JsonStringEnumMemberName("error")] Error
}

/// <summary>A QR code to show, for as long as it is valid, or how the pairing ended.</summary>
public sealed record PairingUpdate([property: JsonPropertyName("event")] PairingState State, string? Code, int? ExpiresInSeconds);

public sealed record SentMessage(string Id, DateTimeOffset Timestamp);

/// <summary>Who sees the status updates (<c>contacts</c>, <c>except</c> some or <c>only</c> some) and how many people that is.</summary>
/// <param name="Known">Whether the phone already told the choice; without it, WhatsApp uses the contacts.</param>
public sealed record StatusAudience(string Who, int People, bool Known);

public enum MediaKind { Image, Video, Audio, Document, Wallpaper }

/// <summary>An uploaded file, with what a message needs to point to it.</summary>
public sealed record UploadedMedia(string Url, string DirectPath, byte[] MediaKey, byte[] FileEncSha256, byte[] FileSha256, ulong FileLength);

public sealed record Contact(string Jid, string? FullName, string? FirstName, string? PushName, string? BusinessName);

public sealed record PhoneNumber(string Jid, bool IsIn, [property: JsonPropertyName("phoneNumber")] string? PhoneJid);

public sealed record UserInfo(string? Status, string? BusinessName);

public sealed record Picture(string Id, string Url);

/// <summary>Whether the number uses WhatsApp Business; null when WhatsApp does not say.</summary>
public sealed record Account([property: JsonPropertyName("business")] bool? IsBusiness);

/// <summary>Someone the account blocked: WhatsApp names them by the private id, and the number is there when the session knows it.</summary>
public sealed record BlockedPerson(string Jid, [property: JsonPropertyName("phoneNumber")] string? PhoneJid, string? Username = null,
    DateTimeOffset? BlockedAt = null);

public enum TypingState { Typing, Recording, Paused }

public sealed record Group(string Jid, string Name, string? Topic, GroupParticipant[] Participants)
{
    public bool OnlyAdminsSend { get; init; }

    /// <summary>Only admins change the name, the picture and the description.</summary>
    public bool OnlyAdminsEdit { get; init; }

    /// <summary>Null when WhatsApp does not say.</summary>
    public bool? OnlyAdminsAdd { get; init; }

    /// <summary>Who enters by the link waits for an admin.</summary>
    public bool AdminsApprove { get; init; }

    /// <summary>Messages disappear after this long; zero is never.</summary>
    public uint DisappearingSeconds { get; init; }
}

public sealed record GroupParticipant(string Jid, [property: JsonPropertyName("phoneNumber")] string? PhoneJid, bool IsAdmin, bool IsSuperAdmin);

public enum ParticipantAction { Add, Remove, Promote, Demote }

/// <summary>How a change went for one person: 0 is done, 403 is someone who only accepts invitations, 409 is who was already in.</summary>
public sealed record ParticipantChange(string Jid, [property: JsonPropertyName("phoneNumber")] string? PhoneJid, int Error);

/// <summary>A setting to change.</summary>
/// <param name="Index">The name of the setting and what it is about, such as <c>["pin_v1", chat]</c>.</param>
/// <param name="Value">The encoded <see cref="Protocol.SyncActionValue"/>.</param>
public sealed record AppStateChange(IReadOnlyList<string> Index, int Version, byte[] Value);

/// <summary>What to change in a group; what is null stays as it is.</summary>
public sealed record GroupSettings
{
    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
    public string? Name { get; init; }

    /// <summary>An empty one takes the description away.</summary>
    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
    public string? Description { get; init; }

    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
    public bool? OnlyAdminsSend { get; init; }

    /// <summary>Only admins change the name, the picture and the description.</summary>
    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
    public bool? OnlyAdminsEdit { get; init; }

    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
    public bool? OnlyAdminsAdd { get; init; }

    /// <summary>Who enters by the link waits for an admin.</summary>
    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
    public bool? AdminsApprove { get; init; }

    /// <summary>Messages disappear after this long; zero stops it.</summary>
    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
    public uint? DisappearingSeconds { get; init; }

    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
    public bool? AllowAdminReports { get; init; }

    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
    public bool? GroupHistory { get; init; }

    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
    public bool? LimitSharing { get; init; }

    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
    public GroupMemberLinkMode? MemberLinkMode { get; init; }

    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
    public GroupMemberShareHistoryMode? MemberShareHistoryMode { get; init; }

    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
    public bool? NoFrequentlyForwarded { get; init; }
}

public sealed record JoinedGroup(string Jid, bool WaitsApproval);

public sealed record MembershipRequest(string Jid, DateTimeOffset? RequestedAt);

/// <summary>The JIDs of the account by phone number and by private id, and its name.</summary>
public sealed record Profile([property: JsonPropertyName("phoneNumber")] string? PhoneJid, string? Lid, string? Name);

public sealed record BusinessProfile(string Description, string? Email, string[] Websites, string[] Categories, string? Address, string? TimeZone, BusinessHours[] Hours);

/// <summary>When a business is open in a day, in the words of WhatsApp: such as <c>mon</c> and <c>specific_hours</c>, in minutes of the day.</summary>
public sealed record BusinessHours(string Day, string Mode, int? OpensAtMinute, int? ClosesAtMinute);

/// <param name="After">Gives the next page; null in the last one.</param>
public sealed record CatalogPage(Product[] Products, string? After);

/// <param name="Code">The code the business gives it.</param>
public sealed record Product(string Id, string? Code, string? Name, string? Description, string? Url, Price? Price, Price? SalePrice, bool IsHidden, string[] Images);

public sealed record Price(long Thousandths, string? Currency)
{
    [JsonIgnore]
    public decimal Amount => Thousandths / 1000m;
}

public sealed record ChatLabel(string Id, string Name, int? Color, string[] Chats);

/// <summary>Whether WhatsApp keeps the account from starting chats, and until when. What it does not say is null.</summary>
public sealed record AccountRestriction(bool? IsActive, string? Kind, DateTimeOffset? EndsAt);

/// <summary>How many chats the account can start in a period. What WhatsApp does not say, as in accounts without a limit, is null.</summary>
/// <param name="Status">NONE, FIRST_WARNING, SECOND_WARNING or CAPPED.</param>
public sealed record NewChatLimit(string? Status, ulong? Limit, ulong? Used, DateTimeOffset? StartedAt, DateTimeOffset? EndsAt)
{
    [JsonIgnore]
    public ulong? Remaining => Limit is { } limit && Used is { } used ? limit - Math.Min(limit, used) : null;
}

/// <summary>A message WhatsApp posts later.</summary>
/// <param name="KeyId">Names the message in the ScheduledPosted event.</param>
/// <param name="Key">Opens it before its time.</param>
/// <param name="IsConfirmed">False when WhatsApp did not answer: it may be scheduled or not, and can be cancelled.</param>
public sealed record ScheduledMessage(MessageReference Reference, string KeyId, byte[] Key, DateTimeOffset SendAt, bool IsConfirmed);

public enum SubgroupKind { Regular, Announcement, General }

public enum UsernameLookupStatus
{
    [JsonStringEnumMemberName("notFound")] NotFound,
    [JsonStringEnumMemberName("keyRequired")] KeyRequired,
    [JsonStringEnumMemberName("found")] Found
}

/// <summary>What WhatsApp answered when looking up an account by its Meta username.</summary>
public sealed record UsernameLookupResult(
    UsernameLookupStatus Status,
    string? Jid = null,
    [property: JsonPropertyName("phoneNumber")] string? PhoneJid = null,
    string? Username = null,
    bool IsBusiness = false,
    string? BusinessName = null);

/// <summary>The voters who chose one option of a poll.</summary>
public sealed record PollOptionVotes(string Name, string[] Voters);

public enum ReceiptVisibility
{
    [JsonStringEnumMemberName("account")] Account,
    [JsonStringEnumMemberName("visible")] Visible,
    [JsonStringEnumMemberName("selfOnly")] SelfOnly
}

public enum GroupMemberLinkMode
{
    [JsonStringEnumMemberName("admin")] Admin,
    [JsonStringEnumMemberName("all")] All
}

public enum GroupMemberShareHistoryMode
{
    [JsonStringEnumMemberName("admin")] Admin,
    [JsonStringEnumMemberName("all")] All
}

public sealed record GroupProfilePicture(string Jid, string? Url, string? DirectPath, string? PhotoId, int? Status);

public enum GroupLookupStatus
{
    [JsonStringEnumMemberName("found")] Found,
    [JsonStringEnumMemberName("truncated")] Truncated,
    [JsonStringEnumMemberName("forbidden")] Forbidden,
    [JsonStringEnumMemberName("notFound")] NotFound,
    [JsonStringEnumMemberName("unknown")] Unknown
}

public sealed record GroupMetadataLookup(GroupLookupStatus Status, string? Jid, Group? Group = null, uint? ParticipantCount = null);

public sealed record GroupOverview(string Jid, string? Name, uint? ParticipantCount, bool IsCommunity, string? ParentJid, bool IsAnnouncement, bool IsGeneral);

public sealed record GroupOverviewLookup(GroupLookupStatus Status, string? Jid, GroupOverview? Overview = null, uint? ParticipantCount = null);

public sealed record GroupRoutingInfo(string[] Participants, string AddressingMode, bool? IsCommunityAnnounce, bool? IsLimitCompanionSharingEnabled);

public sealed record GroupMessageReporter(string Jid, ulong Timestamp, [property: JsonPropertyName("phoneNumber")] string? PhoneJid, string? Username);

public sealed record ReportedGroupMessage(string MessageId, GroupMessageReporter[] Reporters);

public sealed record ReportedGroupMessages(string? AddressingMode, ReportedGroupMessage[] Reports);

public sealed record GroupHistoryShareOutcome(
    string Status,
    string? Reason = null,
    string? Error = null,
    string? Code = null,
    string? BundleMessageId = null,
    string? NoticeMessageId = null,
    int? MessageCount = null,
    int? EncryptedDevices = null,
    int? AddressedDevices = null);

public sealed record GroupHistoryAddResult(ParticipantChange[] Participants, GroupHistoryShareOutcome HistoryShare);

public sealed record NewsletterMetadata(
    string Jid,
    string? Name,
    string? Description,
    ulong? SubscriberCount,
    string Verification,
    string State,
    string? PictureUrl,
    string? PreviewUrl,
    string? InviteCode,
    string? Role,
    long? CreationTime,
    bool? Muted,
    bool? FollowerActivityMuted);

public sealed record NewsletterAdminProfile(string? Id, string? Name, string? PictureId, string? PictureDirectPath);

public sealed record NewsletterReaction(string Code, ulong Count);

public sealed record NewsletterPollVote(byte[] OptionHash, ulong Count);

public sealed record NewsletterMessage(
    string? MessageId,
    ulong ServerId,
    long Timestamp,
    string MessageType,
    bool IsSender,
    System.Text.Json.JsonElement? Message,
    NewsletterReaction[] Reactions,
    NewsletterPollVote[] Votes,
    ulong? ForwardsCount,
    ulong? ViewsCount,
    ulong? ResponsesCount,
    long? OriginalTimestamp,
    long? LastEditTimestampMs,
    NewsletterAdminProfile? AdminProfile);

public sealed record NewsletterFollower(
    string Jid,
    [property: JsonPropertyName("phoneNumber")] string? PhoneJid,
    string? DisplayName,
    string? Username,
    string? Role,
    long? FollowTime,
    NewsletterAdminProfile? AdminProfile);

public sealed record NewsletterAdminInfo(ulong? AdminCount, NewsletterAdminProfile? AdminProfile, bool? AdminProfilesEnabled);

public sealed record NewsletterMyReaction(string Code, long? Timestamp);

public sealed record NewsletterMyPollVote(byte[][] OptionHashes, long? Timestamp);

public sealed record NewsletterMyAddOn(ulong ServerId, NewsletterMyReaction? Reaction, NewsletterMyPollVote? PollVote);

public sealed record NewsletterLiveSubscription(ulong DurationSeconds);

public sealed record CommunityOverview(string Jid, string? Name, uint? ParticipantCount);

public sealed record CommunitySubgroup(string Jid, string? Name, uint? ParticipantCount, long? Creation, string? Owner, string Kind, string Visibility);

public sealed record SubgroupFailure(string Jid, int Error);

public sealed record SubgroupLinkResult(string[] Succeeded, SubgroupFailure[] Failed);

public sealed record BusinessCollection(string Id, string Name, Product[] Products);

public sealed record BusinessCollectionsPage(BusinessCollection[] Collections, string? After);

public sealed record OrderProduct(string Id, string? Name, Price? Price, ulong? Quantity, string[] Images);

public sealed record OrderPriceDetails(string? Currency, Price? Subtotal, Price? Total);

public sealed record BusinessOrder(OrderProduct[] Products, OrderPriceDetails? PriceDetails, long? CreationTimestamp);

public sealed record BusinessProfileUpdate
{
    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
    public string? Address { get; init; }
    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
    public double? Latitude { get; init; }
    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
    public double? Longitude { get; init; }
    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
    public string? Description { get; init; }
    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
    public string? Email { get; init; }
    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
    public IReadOnlyList<string>? Websites { get; init; }
    [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]
    public IReadOnlyList<string>? Categories { get; init; }
}

public sealed record ChatAssignmentsReadiness(bool Complete);

public sealed record BusinessAgent(string Id, string? Name, bool IsDeleted);

public sealed record AgentsSnapshot(bool Complete, BusinessAgent[] Agents);

public sealed record AssignedAgentSnapshot(bool Complete, BusinessAgent? Agent);

public sealed record AssignedChatsSnapshot(bool Complete, string[] Chats);

public sealed record FullChatLabel(
    string Id,
    string Name,
    int? Color,
    int? PredefinedId,
    int? OrderIndex,
    bool? IsActive,
    int? ListType,
    bool? IsImmutable,
    string[] Chats);

public sealed record FullChatLabelInput(
    string Id,
    string Name,
    int? Color = null,
    int? PredefinedId = null,
    int? OrderIndex = null,
    bool? IsActive = null,
    int? ListType = null,
    bool? IsImmutable = null);

public sealed record LabelsRebuildResult(bool Complete, int Labels);

public sealed record BotEntry(string Jid, string? PersonaId);

public sealed record BotSection(string Name, BotEntry[] Bots);

public sealed record BotList(string? Bhash, BotSection[] Sections);

public sealed record HatchBotProfile(string? Name, string? ProfileThumb);

public sealed record OwnUsername(string? Username, string? State, string? Key);

public sealed record MessageIdResult(string Id);

public sealed record CreatedEvent(string Id, string Creator, byte[] Secret);

public enum EventResponse
{
    [JsonStringEnumMemberName("going")] Going,
    [JsonStringEnumMemberName("notGoing")] NotGoing,
    [JsonStringEnumMemberName("maybe")] Maybe
}

public sealed record MediaRetryItem(MessageReference Message, byte[] MediaKey);

public sealed record MediaRetryOutcome(string ChatJid, string Id, string? DirectPath, string? Error);

public sealed record LinkPreviewOptions(ulong? TimeoutSeconds = null, bool? IncludeHqThumbnail = null, bool? MinimalFallback = null);

public sealed record LinkPreviewHqThumbnail(string? DirectPath, byte[]? MediaKey, byte[]? FileSha256, byte[]? FileEncSha256, uint? Width, uint? Height);

public sealed record LinkPreview(string Url, string? Title, string? Description, string? MatchedText, byte[]? JpegThumbnail, LinkPreviewHqThumbnail? HqThumbnail);

public sealed record StickerPackItem(
    string? DirectPath,
    string? Url,
    byte[]? MediaKey,
    byte[]? FileSha256,
    byte[]? FileEncSha256,
    ulong? FileSize,
    string? Mimetype,
    uint? Width,
    uint? Height,
    string[] Emojis,
    string? AccessibilityText);

public sealed record StickerPack(
    string? Id,
    string? Name,
    string? Publisher,
    string? Description,
    string? FileSize,
    string? ImageDataHash,
    bool Animated,
    bool Lottie,
    string? TrayImageId,
    StickerPackItem[] Stickers);

public sealed record FullHistorySyncResult(string RequestId);

public enum DisallowedListAction
{
    [JsonStringEnumMemberName("add")] Add,
    [JsonStringEnumMemberName("remove")] Remove
}

public sealed record DisallowedListUserEntry(string Jid, DisallowedListAction Action, [property: JsonPropertyName("phoneNumber")] string? PhoneJid = null);

public sealed record DisallowedListResult(string? Dhash);

public enum SpamFlow
{
    [JsonStringEnumMemberName("MessageMenu")] MessageMenu,
    [JsonStringEnumMemberName("GroupSpamBannerReport")] GroupSpamBannerReport,
    [JsonStringEnumMemberName("GroupInfoReport")] GroupInfoReport,
    [JsonStringEnumMemberName("ContactInfo")] ContactInfo,
    [JsonStringEnumMemberName("StatusReport")] StatusReport
}

public sealed record SpamReportRequest(
    string MessageId,
    ulong MessageTimestamp,
    string? FromJid = null,
    string? ParticipantJid = null,
    string? GroupJid = null,
    string? GroupSubject = null,
    SpamFlow SpamFlow = SpamFlow.MessageMenu,
    byte[]? RawMessage = null,
    string? MediaType = null,
    string? LocalMessageType = null);

public sealed record SpamReportResult(string? ReportId);

/// <summary>Entry count and estimated retained heap bytes of one internal client collection.</summary>
public sealed record MemoryCollection(ulong Entries, ulong Bytes);

/// <summary>Retained memory reported by an attached client subsystem, such as VoIP.</summary>
public sealed record SubsystemMemory(string Subsystem, string Collection, ulong Entries, ulong Bytes);

/// <summary>A named live memory consumer from a <see cref="MemoryReport"/>.</summary>
public sealed record MemoryConsumer(string Name, ulong Bytes, ulong? Entries = null);

public sealed record MemoryReport(ulong TotalEstimatedBytes, Dictionary<string, ulong> UnboundedCounts, string Summary)
{
    /// <summary>Entry counts and estimated retained bytes for each tracked internal collection.</summary>
    public Dictionary<string, MemoryCollection> Collections { get; init; } = [];

    /// <summary>Retained memory of attached subsystems, such as VoIP.</summary>
    public SubsystemMemory[] Subsystems { get; init; } = [];

    /// <summary>Byte-only metrics, including live receive-queue charges and lifetime peaks.</summary>
    public Dictionary<string, ulong> ByteCounters { get; init; } = [];

    /// <summary>Bounded cache, queue and peak entry counts not listed in <see cref="UnboundedCounts"/>.</summary>
    public Dictionary<string, ulong> Counts { get; init; } = [];

    /// <summary>Returns live retained memory consumers ordered from largest to smallest.</summary>
    /// <param name="includeZero">Include tracked items currently reporting zero bytes.</param>
    public IReadOnlyList<MemoryConsumer> GetMemoryBreakdown(bool includeZero = false)
    {
        List<MemoryConsumer> items = [];
        foreach (var (name, stats) in Collections)
        {
            if (includeZero || stats.Bytes > 0)
            {
                items.Add(new(name, stats.Bytes, stats.Entries));
            }
        }

        foreach (var subsystem in Subsystems)
        {
            if (includeZero || subsystem.Bytes > 0)
            {
                items.Add(new($"{subsystem.Subsystem}.{subsystem.Collection}", subsystem.Bytes, subsystem.Entries));
            }
        }

        foreach (var (name, bytes) in ByteCounters)
        {
            // High-water marks (*_peak) are lifetime peaks rather than currently retained memory.
            if (name.EndsWith("_peak", StringComparison.Ordinal))
            {
                continue;
            }

            if (includeZero || bytes > 0)
            {
                items.Add(new(name, bytes));
            }
        }

        items.Sort(static (a, b) =>
        {
            var byBytes = b.Bytes.CompareTo(a.Bytes);
            return byBytes != 0 ? byBytes : StringComparer.Ordinal.Compare(a.Name, b.Name);
        });
        return items;
    }

    /// <summary>Returns the top non-zero live memory consumers, ordered from largest to smallest.</summary>
    public IReadOnlyList<MemoryConsumer> GetTopConsumers(int count = 10)
    {
        ArgumentOutOfRangeException.ThrowIfNegativeOrZero(count);
        var items = GetMemoryBreakdown(includeZero: false);
        return items.Count <= count ? items : [.. items.Take(count)];
    }
}

/// <summary>Storage backend footprint, such as the SQLite page cache, database pages and WAL size.</summary>
public sealed record StorageResourceReport(
    ulong? MemoryBytes,
    ulong TotalBytes,
    ulong? Pages,
    ulong? FreePages,
    ulong? WalBytes,
    ulong? IoReadBytes,
    ulong? IoWriteBytes);

/// <summary>Transport read/write framing buffers and TLS/Noise state estimate.</summary>
public sealed record TransportResourceReport(
    ulong? ReadBufferBytes,
    ulong? WriteBufferBytes,
    ulong? TlsStateBytes,
    ulong TotalBytes);

/// <summary>HTTP client connection pool and in-flight buffer estimate.</summary>
public sealed record HttpResourceReport(
    ulong? PoolConnections,
    ulong? PoolBufferBytes,
    ulong? InflightBytes,
    ulong TotalBytes);

/// <summary>Point-in-time retained resource footprint across client collections, SQLite storage, transport and HTTP.</summary>
public sealed record ResourceReport(
    ulong TotalEstimatedBytes,
    MemoryReport Client,
    StorageResourceReport Storage,
    TransportResourceReport? Transport,
    HttpResourceReport? Http,
    string Summary);

/// <summary>Single-call health snapshot of a WhatsApp session: readiness, reachability, traffic stats and resources.</summary>
public sealed record SessionHealth(
    bool IsPaired,
    bool IsConnected,
    bool IsLoggedIn,
    bool IsReady,
    ReachabilityState Reachability,
    ClientStats Stats,
    ResourceReport Resources);

/// <summary>OS-level resource metrics of the <c>whatsapp-bridge</c> process hosting one WhatsApp line.</summary>
public sealed record BridgeProcessMetrics(
    int ProcessId,
    long WorkingSetBytes,
    long PrivateMemoryBytes,
    long VirtualMemoryBytes,
    TimeSpan TotalProcessorTime,
    int ThreadCount,
    DateTimeOffset StartedAt);

/// <summary>Combined OS process metrics and WhatsApp session health/memory snapshot for one bridge instance.</summary>
public sealed record BridgeHealthSnapshot(
    BridgeProcessMetrics Process,
    SessionHealth Session);

public sealed record ClientStats(
    ulong BytesSent,
    ulong BytesReceived,
    ulong FramesSent,
    ulong FramesReceived,
    ulong MessagesSent,
    ulong MessagesReceived,
    ulong EventsDropped,
    ulong DevicesUnkeyedTotal,
    ulong Reconnects,
    uint ReconnectErrors,
    ulong ResendsThrottled,
    ulong MessagesSuppressedDuplicate,
    ulong LastDataReceivedMs);

public enum ReachabilityState
{
    [JsonStringEnumMemberName("reachable")] Reachable,
    [JsonStringEnumMemberName("reconnecting")] Reconnecting,
    [JsonStringEnumMemberName("paused")] Paused,
    [JsonStringEnumMemberName("unsupervised")] Unsupervised,
    [JsonStringEnumMemberName("finished")] Finished,
    [JsonStringEnumMemberName("unknown")] Unknown
}

public sealed record CallLinkPreview(
    string Token,
    bool Video,
    string Creator,
    [property: JsonPropertyName("creatorPhoneNumber")] string? CreatorPhoneJid,
    bool WaitingRoomEnabled,
    bool IsAdmin);

public sealed record CallLinkJoin(
    string Token,
    bool Video,
    string CallId,
    string CallCreator,
    bool WaitingRoomEnabled,
    bool InWaitingRoom,
    bool IsAdmin);

public sealed record GroupCallDevice(
    string Jid,
    string? Platform,
    uint? Pid,
    uint? CapabilityVersion);

public sealed record GroupCallParticipant(
    string Jid,
    string? State,
    string? ParticipantType,
    uint? Error,
    GroupCallDevice[] Devices);

public sealed record GroupCallLobby(
    string CallId,
    string CallCreator,
    string? GroupJid,
    uint TransactionId,
    string Media,
    uint ConnectedLimit,
    bool Joinable,
    bool AvUpgradable,
    bool RekeyRequested,
    GroupCallParticipant[] Participants);
