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

public sealed record BlockedPerson(string Jid, [property: JsonPropertyName("phoneNumber")] string? PhoneJid);

public enum TypingState { Typing, Recording, Paused }

public sealed record Group(string Jid, string Name, string? Topic, GroupParticipant[] Participants);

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
