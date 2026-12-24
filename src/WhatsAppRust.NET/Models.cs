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

public enum MediaKind { Image, Video, Audio, Document }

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
