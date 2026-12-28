using System.Security.Cryptography;
using System.Text.Json;

using Google.Protobuf;

using WhatsAppRust.NET.Protocol;

namespace WhatsAppRust.NET;

/// <summary>
/// Something that happened in the session. The <c>Get</c> methods read the common ones and give null for the others;
/// docs/events.md lists every type and its fields.
/// </summary>
public sealed record WhatsAppEvent(string Type, JsonElement Data)
{
    /// <summary>A message received, or sent by another device of the account.</summary>
    public IncomingMessage? GetMessage() => Type == "Message"
        ? new(Data.GetProperty("Info").Deserialize(WireJson.Default.MessageInfo)!, GetProtobuf("Message", Message.Parser))
        : null;

    /// <summary>A part of the old conversations, sent by the phone after linking or when asked.</summary>
    public HistorySync? GetHistory() => Type == "HistorySync" ? GetProtobuf("Data", HistorySync.Parser) : null;

    public Receipt? GetReceipt() => Type == "Receipt" ? Data.Deserialize(WireJson.Default.Receipt) : null;

    public Presence? GetPresence() => Type == "Presence" ? Data.Deserialize(WireJson.Default.Presence) : null;

    public ChatPresence? GetChatPresence() => Type == "ChatPresence" ? Data.Deserialize(WireJson.Default.ChatPresence) : null;

    /// <summary>CallOffer when it starts to ring, CallAccept, CallReject and CallTerminate for what comes after.</summary>
    public CallSignal? GetCall() => Type is "CallOffer" or "CallOfferNotice" or "CallAccept" or "CallReject" or "CallTerminate"
        ? Data.Deserialize(WireJson.Default.CallSignal)
        : null;

    /// <summary>The answer to <see cref="WhatsAppClient.RequestMediaAsync"/>.</summary>
    public MediaRetry? GetMediaRetry() => Type == "MediaRetry" ? Data.Deserialize(WireJson.Default.MediaRetry) : null;

    /// <summary>Something changed in a group: its people, its name or its settings.</summary>
    public GroupChange? GetGroupChange() => Type == "Group" ? Data.Deserialize(WireJson.Default.GroupChange) : null;

    /// <summary>WhatsApp began or stopped to keep the account from starting chats.</summary>
    public AccountRestriction? GetRestriction() => Type == "Restriction" ? Data.Deserialize(WireJson.Default.AccountRestriction) : null;

    /// <summary>The time of a scheduled message came: this opens the message received before with the same key.</summary>
    public ScheduledKey? GetScheduledKey() => Type == "ScheduledRevealed" ? Data.Deserialize(WireJson.Default.ScheduledKey) : null;

    /// <summary>Reads a field that carries a protobuf, such as the <c>Action</c> of a Pin.</summary>
    public T GetProtobuf<T>(string field, MessageParser<T> parser) where T : IMessage<T>
    {
        ArgumentNullException.ThrowIfNull(parser);
        return parser.ParseFrom(Data.GetProperty(field).GetProperty("protobuf").GetBytesFromBase64());
    }
}

/// <summary>What WhatsApp says about a message. The alternative addresses are the phone number of a private id, or the other way.</summary>
public sealed record MessageInfo(string Id, string Chat, string Sender, string SenderAlt, string RecipientAlt, bool IsFromMe, string PushName, DateTimeOffset Timestamp);

/// <summary>A message and what it carries.</summary>
public sealed record IncomingMessage(MessageInfo Info, Message Content)
{
    public string Id => Info.Id;

    public string Chat => Info.Chat;

    /// <summary>Who wrote it, without the device it was written on.</summary>
    public string Sender
    {
        get
        {
            var at = Info.Sender.IndexOf('@', StringComparison.Ordinal);
            var device = Info.Sender.IndexOf(':', StringComparison.Ordinal);
            return device >= 0 && device < at ? Info.Sender[..device] + Info.Sender[at..] : Info.Sender;
        }
    }

    /// <summary>The text, or the caption of a file; null when it has neither.</summary>
    public string? Text => new[]
    {
        Content.Conversation, Content.ExtendedTextMessage?.Text, Content.ImageMessage?.Caption, Content.VideoMessage?.Caption,
        Content.DocumentMessage?.Caption, Content.DocumentWithCaptionMessage?.Message?.DocumentMessage?.Caption
    }.FirstOrDefault(x => !string.IsNullOrEmpty(x));

    /// <summary>The part to give to <see cref="WhatsAppClient.DownloadAsync"/>; null when the message has no file.</summary>
    public IMessage? Media => (IMessage?)Content.ImageMessage ?? (IMessage?)Content.VideoMessage ?? (IMessage?)Content.AudioMessage
        ?? (IMessage?)Content.DocumentMessage ?? (IMessage?)Content.StickerMessage ?? Content.DocumentWithCaptionMessage?.Message?.DocumentMessage;

    /// <summary>The poll, to vote in it or to open its votes; null when the message is not one.</summary>
    public Poll? GetPoll()
    {
        var poll = Content.PollCreationMessage ?? Content.PollCreationMessageV2 ?? Content.PollCreationMessageV3;
        return poll is null ? null : new(Reference, Content.MessageContextInfo?.MessageSecret.ToByteArray() ?? [], [.. poll.Options.Select(x => x.OptionName)]);
    }

    /// <summary>Names the key a scheduled message waits for; null when the message is not one.</summary>
    public string? ScheduledKeyId => Content.ConditionalRevealMessage is
    { ConditionalRevealMessageType: Message.Types.ConditionalRevealMessage.Types.ConditionalRevealMessageType.ScheduledMessage } sealedMessage
        ? sealedMessage.RevealKeyId : null;

    /// <summary>Opens a scheduled message, which arrives before its time.</summary>
    /// <exception cref="ArgumentException">The key is of another message.</exception>
    public IncomingMessage Open(ScheduledKey key)
    {
        ArgumentNullException.ThrowIfNull(key);
        if (ScheduledKeyId is null || ScheduledKeyId != key.KeyId)
        {
            throw new ArgumentException("The key is not of this message.", nameof(key));
        }

        const int tagLength = 16;
        var closed = Content.ConditionalRevealMessage.EncPayload.Span;
        if (closed.Length < tagLength)
        {
            throw new CryptographicException("The message is not complete.");
        }

        var opened = new byte[closed.Length - tagLength];
        using var aes = new AesGcm(key.Key, tagLength);
        aes.Decrypt(Content.ConditionalRevealMessage.EncIv.Span, closed[..^tagLength], closed[^tagLength..], opened);
        var message = Message.Parser.ParseFrom(opened);
        if (Content.MessageContextInfo is { HasMessageSecret: true } context && message.MessageContextInfo is not { HasMessageSecret: true })
        {
            (message.MessageContextInfo ??= new()).MessageSecret = context.MessageSecret;
        }

        return this with { Content = message };
    }

    /// <summary>What names this message to react to it or, when it is of this account, edit or delete it.</summary>
    public MessageReference Reference => new(Chat, Id, Info.IsFromMe, Jid.IsGroup(Chat) ? Sender : null);
}

/// <summary>Names a message.</summary>
/// <param name="Sender">Who wrote it; needed for a message of someone else in a group.</param>
public sealed record MessageReference(string Chat, string Id, bool IsFromMe, string? Sender = null)
{
    /// <summary>Who wrote it; null for the account itself. In a chat with one person, it is that person.</summary>
    internal string? Author => IsFromMe ? null : Sender ?? Chat;

    internal MessageKey ToKey()
    {
        var key = new MessageKey { RemoteJid = Chat, FromMe = IsFromMe, Id = Id };
        if (Sender is not null && !IsFromMe)
        {
            key.Participant = Sender;
        }

        return key;
    }
}

/// <summary>A poll, the options it has and the secret that opens its votes.</summary>
public sealed record Poll(MessageReference Reference, byte[] Secret, IReadOnlyList<string> Options);

/// <summary>Opens a scheduled message.</summary>
/// <param name="Chat">Where the message is; null when WhatsApp does not say.</param>
public sealed record ScheduledKey(string KeyId, byte[] Key, string? Chat);

/// <summary>What changed in a group.</summary>
/// <param name="Jid">The group.</param>
/// <param name="By">Who did it.</param>
/// <param name="Change">
/// The name WhatsApp gives it. With <c>People</c>: add, remove, promote, demote, modify, created_membership_requests and
/// revoked_membership_requests. With <c>Text</c>: subject, description (null when taken away) and member_add_mode. With
/// <c>On</c>: membership_approval_mode. With <c>Seconds</c>: ephemeral. Alone: announcement, not_announcement, locked,
/// unlocked and others.
/// </param>
public sealed record GroupChange(string Jid, string By, string ByAlt, DateTimeOffset Timestamp, string Change, ChangedPerson[]? People, string? Text, bool? On, uint? Seconds);

public sealed record ChangedPerson(string Jid, string Alt);

/// <summary>Messages arrived (<c>""</c>), were read (<c>read</c>), were played (<c>played</c>), or were read by this account elsewhere (<c>read-self</c>).</summary>
public sealed record Receipt(string Chat, string Sender, string SenderAlt, bool IsFromMe, bool IsGroup, string[] MessageIds, string Type, DateTimeOffset Timestamp);

public sealed record Presence(string From, bool Unavailable, DateTimeOffset? LastSeen);

/// <summary>Someone types (<c>composing</c>), records (<c>composing</c> with the media <c>audio</c>) or stopped (<c>paused</c>).</summary>
public sealed record ChatPresence(string Chat, string Sender, string SenderAlt, bool IsFromMe, bool IsGroup, string State, string Media);

public sealed record CallSignal(
    string From,
    string CallCreator,
    string CallId,
    DateTimeOffset Timestamp,
    string? CallCreatorAlt,
    string? Media,
    string? GroupJid,
    bool IsLightweight = false,
    string? SilenceReason = null);

/// <summary>A null path means that the phone does not have the file either.</summary>
public sealed record MediaRetry(string ChatId, string MessageId, bool FromMe, string? DirectPath);
