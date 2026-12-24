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
    public CallSignal? GetCall() => Type.StartsWith("Call", StringComparison.Ordinal) ? Data.Deserialize(WireJson.Default.CallSignal) : null;

    /// <summary>The answer to <see cref="WhatsAppClient.RequestMediaAsync"/>.</summary>
    public MediaRetry? GetMediaRetry() => Type == "MediaRetry" ? Data.Deserialize(WireJson.Default.MediaRetry) : null;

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

    /// <summary>What names this message to react to it or, when it is of this account, edit or delete it.</summary>
    public MessageReference Reference => new(Chat, Id, Info.IsFromMe, Jid.IsGroup(Chat) ? Sender : null);
}

/// <summary>Names a message.</summary>
/// <param name="Sender">Who wrote it; needed for a message of someone else in a group.</param>
public sealed record MessageReference(string Chat, string Id, bool IsFromMe, string? Sender = null)
{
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

/// <summary>Messages arrived (<c>""</c>), were read (<c>read</c>), were played (<c>played</c>), or were read by this account elsewhere (<c>read-self</c>).</summary>
public sealed record Receipt(string Chat, string Sender, string SenderAlt, bool IsFromMe, bool IsGroup, string[] MessageIds, string Type, DateTimeOffset Timestamp);

public sealed record Presence(string From, bool Unavailable, DateTimeOffset? LastSeen);

/// <summary>Someone types (<c>composing</c>), records (<c>composing</c> with the media <c>audio</c>) or stopped (<c>paused</c>).</summary>
public sealed record ChatPresence(string Chat, string Sender, string SenderAlt, bool IsFromMe, bool IsGroup, string State, string Media);

public sealed record CallSignal(string From, string CallCreator, string CallId, DateTimeOffset Timestamp, string? CallCreatorAlt, string? Media, string? GroupJid);

/// <summary>A null path means that the phone does not have the file either.</summary>
public sealed record MediaRetry(string ChatId, string MessageId, bool FromMe, string? DirectPath);
