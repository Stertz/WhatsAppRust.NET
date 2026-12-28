using Google.Protobuf;

using WhatsAppRust.NET.Protocol;

namespace WhatsAppRust.NET;

public sealed partial class WhatsAppClient
{
    /// <summary>
    /// Sends any WhatsApp message and waits until WhatsApp has it. The other methods build the common ones. To post a
    /// status update, send it to <see cref="Jid.Status"/>.
    /// </summary>
    /// <param name="id">An id from <see cref="GenerateMessageIdAsync"/>, to know the message before it is sent.</param>
    /// <exception cref="WhatsAppException"><see cref="WhatsAppException.MayHaveBeenSent"/> says whether it is safe to send it again.</exception>
    public Task<SentMessage> SendAsync(string to, Message message, string? id = null, CancellationToken cancellationToken = default) =>
        SendAsync(to, message, new SendOptions(id, false), cancellationToken);

    /// <summary>Sends a message received or sent before to another chat, marked as forwarded. Its file is not uploaded again.</summary>
    public Task<SentMessage> ForwardAsync(string to, Message message, CancellationToken cancellationToken = default) =>
        SendAsync(to, message, new SendOptions(null, true), cancellationToken);

    private Task<SentMessage> SendAsync(string to, Message message, SendOptions options, CancellationToken cancellationToken)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(to);
        ArgumentNullException.ThrowIfNull(message);
        return ReadAsync(HttpMethod.Post, "v1/messages/raw",
            Json(new(to, message.ToByteArray(), options), WireJson.Default.SendRequest), WireJson.Default.SentMessage, cancellationToken);
    }

    /// <summary>Sends a text, optionally as the answer to another message.</summary>
    public Task<SentMessage> SendTextAsync(string to, string text, IncomingMessage? replyTo = null, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(text);
        var message = replyTo is null ? new Message { Conversation = text } : new Message
        {
            ExtendedTextMessage = new()
            {
                Text = text,
                ContextInfo = new() { StanzaId = replyTo.Id, Participant = replyTo.Sender, QuotedMessage = replyTo.Content }
            }
        };
        return SendAsync(to, message, cancellationToken: cancellationToken);
    }

    /// <summary>Sends a JPEG or PNG picture.</summary>
    public async Task<SentMessage> SendImageAsync(string to, byte[] image, string? caption = null, string mimeType = "image/jpeg",
        CancellationToken cancellationToken = default)
    {
        var file = await UploadAsync(image, MediaKind.Image, cancellationToken).ConfigureAwait(false);
        var content = new Message.Types.ImageMessage
        {
            Url = file.Url,
            DirectPath = file.DirectPath,
            Mimetype = mimeType,
            MediaKey = Bytes(file.MediaKey),
            FileSha256 = Bytes(file.FileSha256),
            FileEncSha256 = Bytes(file.FileEncSha256),
            FileLength = file.FileLength,
            MediaKeyTimestamp = Now
        };
        if (caption is not null)
        {
            content.Caption = caption;
        }

        return await SendAsync(to, new Message { ImageMessage = content }, cancellationToken: cancellationToken).ConfigureAwait(false);
    }

    /// <summary>Sends an MP4 video.</summary>
    public async Task<SentMessage> SendVideoAsync(string to, byte[] video, string? caption = null, string mimeType = "video/mp4",
        CancellationToken cancellationToken = default)
    {
        var file = await UploadAsync(video, MediaKind.Video, cancellationToken).ConfigureAwait(false);
        var content = new Message.Types.VideoMessage
        {
            Url = file.Url,
            DirectPath = file.DirectPath,
            Mimetype = mimeType,
            MediaKey = Bytes(file.MediaKey),
            FileSha256 = Bytes(file.FileSha256),
            FileEncSha256 = Bytes(file.FileEncSha256),
            FileLength = file.FileLength,
            MediaKeyTimestamp = Now
        };
        if (caption is not null)
        {
            content.Caption = caption;
        }

        return await SendAsync(to, new Message { VideoMessage = content }, cancellationToken: cancellationToken).ConfigureAwait(false);
    }

    /// <summary>Sends a sound. A voice message must be Ogg with Opus, which is what phones play as one.</summary>
    public async Task<SentMessage> SendAudioAsync(string to, byte[] audio, bool voice = false, string mimeType = "audio/ogg; codecs=opus",
        CancellationToken cancellationToken = default)
    {
        var file = await UploadAsync(audio, MediaKind.Audio, cancellationToken).ConfigureAwait(false);
        return await SendAsync(to, new Message
        {
            AudioMessage = new()
            {
                Url = file.Url,
                DirectPath = file.DirectPath,
                Mimetype = mimeType,
                Ptt = voice,
                MediaKey = Bytes(file.MediaKey),
                FileSha256 = Bytes(file.FileSha256),
                FileEncSha256 = Bytes(file.FileEncSha256),
                FileLength = file.FileLength,
                MediaKeyTimestamp = Now
            }
        }, cancellationToken: cancellationToken).ConfigureAwait(false);
    }

    /// <summary>Sends any file, with its name.</summary>
    public async Task<SentMessage> SendDocumentAsync(string to, byte[] document, string fileName, string? caption = null,
        string mimeType = "application/octet-stream", CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(fileName);
        var file = await UploadAsync(document, MediaKind.Document, cancellationToken).ConfigureAwait(false);
        var content = new Message.Types.DocumentMessage
        {
            Url = file.Url,
            DirectPath = file.DirectPath,
            Mimetype = mimeType,
            Title = fileName,
            FileName = fileName,
            MediaKey = Bytes(file.MediaKey),
            FileSha256 = Bytes(file.FileSha256),
            FileEncSha256 = Bytes(file.FileEncSha256),
            FileLength = file.FileLength,
            MediaKeyTimestamp = Now
        };
        if (caption is not null)
        {
            content.Caption = caption;
        }

        return await SendAsync(to, new Message { DocumentMessage = content }, cancellationToken: cancellationToken).ConfigureAwait(false);
    }

    /// <summary>Sends a sticker: a WebP of 512 by 512.</summary>
    public async Task<SentMessage> SendStickerAsync(string to, byte[] webp, bool animated = false, CancellationToken cancellationToken = default)
    {
        var file = await UploadAsync(webp, MediaKind.Image, cancellationToken).ConfigureAwait(false);
        return await SendAsync(to, new Message
        {
            StickerMessage = new()
            {
                Url = file.Url,
                DirectPath = file.DirectPath,
                Mimetype = "image/webp",
                IsAnimated = animated,
                MediaKey = Bytes(file.MediaKey),
                FileSha256 = Bytes(file.FileSha256),
                FileEncSha256 = Bytes(file.FileEncSha256),
                FileLength = file.FileLength,
                MediaKeyTimestamp = Now
            }
        }, cancellationToken: cancellationToken).ConfigureAwait(false);
    }

    /// <summary>Sends a place on the map.</summary>
    public Task<SentMessage> SendLocationAsync(string to, double latitude, double longitude, string? name = null, string? address = null,
        CancellationToken cancellationToken = default)
    {
        var place = new Message.Types.LocationMessage { DegreesLatitude = latitude, DegreesLongitude = longitude };
        if (name is not null)
        {
            place.Name = name;
        }

        if (address is not null)
        {
            place.Address = address;
        }

        return SendAsync(to, new Message { LocationMessage = place }, cancellationToken: cancellationToken);
    }

    /// <summary>Pins a message at the top of the chat, for everyone: for 24 hours, 7 or 30 days.</summary>
    public Task<SentMessage> PinMessageAsync(MessageReference message, TimeSpan duration, CancellationToken cancellationToken = default)
    {
        if (duration.TotalDays is not (1 or 7 or 30))
        {
            throw new ArgumentOutOfRangeException(nameof(duration), "WhatsApp pins for 1, 7 or 30 days.");
        }

        return SendPinAsync(message, Message.Types.PinInChatMessage.Types.Type.PinForAll, (uint)duration.TotalSeconds, cancellationToken);
    }

    public Task<SentMessage> UnpinMessageAsync(MessageReference message, CancellationToken cancellationToken = default) =>
        SendPinAsync(message, Message.Types.PinInChatMessage.Types.Type.UnpinForAll, 0, cancellationToken);

    private Task<SentMessage> SendPinAsync(MessageReference message, Message.Types.PinInChatMessage.Types.Type type, uint seconds, CancellationToken cancellationToken)
    {
        ArgumentNullException.ThrowIfNull(message);
        return SendAsync(message.Chat, new Message
        {
            PinInChatMessage = new() { Key = message.ToKey(), Type = type, SenderTimestampMs = DateTimeOffset.UtcNow.ToUnixTimeMilliseconds() },
            MessageContextInfo = new() { MessageAddOnDurationInSecs = seconds }
        }, cancellationToken: cancellationToken);
    }

    /// <summary>
    /// Makes the messages of a chat with one person disappear after some time; zero stops it. For a group, use
    /// <see cref="ChangeGroupAsync"/>.
    /// </summary>
    public Task<SentMessage> SetDisappearingAsync(string person, TimeSpan after, CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(person);
        if (Jid.IsGroup(person))
        {
            throw new ArgumentException("Change the settings of the group.", nameof(person));
        }

        return SendAsync(person, new Message
        {
            ProtocolMessage = new()
            {
                Type = Message.Types.ProtocolMessage.Types.Type.EphemeralSetting,
                EphemeralExpiration = checked((uint)after.TotalSeconds),
                EphemeralSettingTimestamp = Now,
                DisappearingMode = new()
                {
                    Initiator = DisappearingMode.Types.Initiator.ChangedInChat,
                    Trigger = DisappearingMode.Types.Trigger.Unknown
                }
            }
        }, cancellationToken: cancellationToken);
    }

    /// <summary>Reacts to a message with an emoji; an empty one takes the reaction back.</summary>
    public Task<SentMessage> SendReactionAsync(MessageReference message, string emoji, CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(message);
        ArgumentNullException.ThrowIfNull(emoji);
        return SendAsync(message.Chat, new Message
        {
            ReactionMessage = new() { Key = message.ToKey(), Text = emoji, SenderTimestampMs = DateTimeOffset.UtcNow.ToUnixTimeMilliseconds() }
        }, cancellationToken: cancellationToken);
    }

    /// <summary>Changes the text of a message of this account. WhatsApp takes it for about 15 minutes.</summary>
    public Task<SentMessage> EditTextAsync(MessageReference message, string text, CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(message);
        ArgumentException.ThrowIfNullOrWhiteSpace(text);
        return SendAsync(message.Chat, new Message
        {
            EditedMessage = new()
            {
                Message = new()
                {
                    ProtocolMessage = new()
                    {
                        Key = message.ToKey(),
                        Type = Message.Types.ProtocolMessage.Types.Type.MessageEdit,
                        EditedMessage = new() { Conversation = text },
                        TimestampMs = DateTimeOffset.UtcNow.ToUnixTimeMilliseconds()
                    }
                }
            }
        }, cancellationToken: cancellationToken);
    }

    /// <summary>Deletes a message for everyone.</summary>
    public Task<SentMessage> DeleteMessageAsync(MessageReference message, CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(message);
        return SendAsync(message.Chat, new Message
        {
            ProtocolMessage = new() { Key = message.ToKey(), Type = Message.Types.ProtocolMessage.Types.Type.Revoke }
        }, cancellationToken: cancellationToken);
    }

    /// <summary>Votes in a poll with the whole choice of the account; without options the vote is taken back.</summary>
    /// <param name="secret">The <c>MessageContextInfo.MessageSecret</c> of the message of the poll.</param>
    public Task VotePollAsync(MessageReference poll, byte[] secret, IReadOnlyList<string> options, CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(poll);
        ArgumentNullException.ThrowIfNull(secret);
        ArgumentNullException.ThrowIfNull(options);
        return DoAsync(HttpMethod.Post, "v1/polls/vote",
            Json(new(poll.Chat, poll.Id, poll.Author, secret, options), WireJson.Default.VoteRequest), cancellationToken);
    }

    /// <summary>Tells who wrote them that messages were read.</summary>
    /// <param name="sender">Who wrote them; needed in a group.</param>
    public Task MarkReadAsync(string chat, IReadOnlyList<string> ids, string? sender = null, CancellationToken cancellationToken = default) =>
        MarkReadAsync(chat, ids, sender, (ReceiptVisibility?)null, cancellationToken);

    /// <summary>Tells who wrote them that messages were read, with explicit receipt visibility.</summary>
    public Task MarkReadAsync(string chat, IReadOnlyList<string> ids, string? sender, ReceiptVisibility visibility, CancellationToken cancellationToken = default) =>
        MarkReadAsync(chat, ids, sender, (ReceiptVisibility?)visibility, cancellationToken);

    private Task MarkReadAsync(string chat, IReadOnlyList<string> ids, string? sender, ReceiptVisibility? visibility, CancellationToken cancellationToken)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(chat);
        ArgumentNullException.ThrowIfNull(ids);
        return DoAsync(HttpMethod.Post, "v1/messages/read", Json(new(chat, sender ?? "", ids, visibility), WireJson.Default.ReadRequest), cancellationToken);
    }

    /// <summary>Tells who sent them that voice messages were heard.</summary>
    /// <param name="sender">Who sent them; needed in a group.</param>
    public Task MarkPlayedAsync(string chat, IReadOnlyList<string> ids, string? sender = null, CancellationToken cancellationToken = default) =>
        MarkPlayedAsync(chat, ids, sender, (ReceiptVisibility?)null, cancellationToken);

    /// <summary>Tells who sent them that voice messages were heard, with explicit receipt visibility.</summary>
    public Task MarkPlayedAsync(string chat, IReadOnlyList<string> ids, string? sender, ReceiptVisibility visibility, CancellationToken cancellationToken = default) =>
        MarkPlayedAsync(chat, ids, sender, (ReceiptVisibility?)visibility, cancellationToken);

    private Task MarkPlayedAsync(string chat, IReadOnlyList<string> ids, string? sender, ReceiptVisibility? visibility, CancellationToken cancellationToken)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(chat);
        ArgumentNullException.ThrowIfNull(ids);
        return DoAsync(HttpMethod.Post, "v1/messages/played", Json(new(chat, sender ?? "", ids, visibility), WireJson.Default.ReadRequest), cancellationToken);
    }

    public Task<string> GenerateMessageIdAsync(CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Post, "v1/messages/generate-id", null, WireJson.Default.String, cancellationToken);

    /// <summary>Asks the phone for messages before the oldest one known. They come later, as a HistorySync event.</summary>
    public Task RequestHistoryAsync(MessageReference oldest, DateTimeOffset sentAt, int count = 50, CancellationToken cancellationToken = default) =>
        RequestHistoryAsync(oldest, sentAt, count, null, cancellationToken);

    /// <summary>Asks the phone for messages before the oldest one known, using a caller-supplied request ID.</summary>
    public Task RequestHistoryAsync(MessageReference oldest, DateTimeOffset sentAt, int count, string? requestId, CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(oldest);
        return DoAsync(HttpMethod.Post, "v1/history/request",
            Json(new(oldest.Chat, oldest.Id, oldest.IsFromMe, sentAt, count, requestId), WireJson.Default.HistoryRequest), cancellationToken);
    }

    /// <summary>Requests a full history sync from the primary device and returns the request ID.</summary>
    public Task<FullHistorySyncResult> RequestFullHistorySyncAsync(ulong? fromTimestamp = null, uint? durationDays = null, string? requestId = null, CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Post, "v1/history/full-sync",
            Json(new(fromTimestamp, durationDays, requestId), WireJson.Default.FullHistorySyncRequest),
            WireJson.Default.FullHistorySyncResult, cancellationToken);

    /// <summary>Sends a text comment under a Community Announcement Group post and returns the sent message ID.</summary>
    public async Task<string> SendCommentTextAsync(MessageReference parent, string text, CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(parent);
        ArgumentException.ThrowIfNullOrWhiteSpace(text);
        var res = await ReadAsync(HttpMethod.Post, "v1/comments/text",
            Json(new(parent.Chat, parent.Id, parent.IsFromMe, parent.Sender, text), WireJson.Default.CommentTextRequest),
            WireJson.Default.MessageIdResult, cancellationToken).ConfigureAwait(false);
        return res.Id;
    }

    /// <summary>Sends a raw protobuf comment under a Community Announcement Group post and returns the sent message ID.</summary>
    public async Task<string> SendCommentAsync(MessageReference parent, Message body, CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(parent);
        ArgumentNullException.ThrowIfNull(body);
        var res = await ReadAsync(HttpMethod.Post, "v1/comments/raw",
            Json(new(parent.Chat, parent.Id, parent.IsFromMe, parent.Sender, body.ToByteArray()), WireJson.Default.CommentRawRequest),
            WireJson.Default.MessageIdResult, cancellationToken).ConfigureAwait(false);
        return res.Id;
    }

    /// <summary>Creates an end-to-end encrypted WhatsApp event message in a chat.</summary>
    public Task<CreatedEvent> CreateEventAsync(string chat, string name, string? description = null, long? startTime = null,
        long? endTime = null, string? joinLink = null, bool? isScheduledCall = null, bool? extraGuestsAllowed = null,
        CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(chat);
        ArgumentException.ThrowIfNullOrWhiteSpace(name);
        return ReadAsync(HttpMethod.Post, "v1/events/create",
            Json(new(chat, name, description, startTime, endTime, joinLink, isScheduledCall, extraGuestsAllowed), WireJson.Default.CreateEventRequest),
            WireJson.Default.CreatedEvent, cancellationToken);
    }

    /// <summary>Responds (RSVPs) to an encrypted WhatsApp event message and returns the sent message ID.</summary>
    public async Task<string> RespondToEventAsync(string chat, string eventId, byte[] secret, EventResponse response,
        string? creatorJid = null, int? extraGuestCount = null, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(chat);
        ArgumentException.ThrowIfNullOrWhiteSpace(eventId);
        ArgumentNullException.ThrowIfNull(secret);
        var res = await ReadAsync(HttpMethod.Post, "v1/events/respond",
            Json(new(chat, eventId, creatorJid, secret, response, extraGuestCount), WireJson.Default.RespondEventRequest),
            WireJson.Default.MessageIdResult, cancellationToken).ConfigureAwait(false);
        return res.Id;
    }

    /// <summary>Edits a message using encrypted edit semantics with its message secret and returns the sent message ID.</summary>
    public async Task<string> EditEncryptedMessageAsync(string recipient, string originalId, byte[] secret, Message newContent, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(recipient);
        ArgumentException.ThrowIfNullOrWhiteSpace(originalId);
        ArgumentNullException.ThrowIfNull(secret);
        ArgumentNullException.ThrowIfNull(newContent);
        var res = await ReadAsync(HttpMethod.Post, "v1/messages/edit-encrypted",
            Json(new(recipient, originalId, secret, newContent.ToByteArray()), WireJson.Default.EditEncryptedRequest),
            WireJson.Default.MessageIdResult, cancellationToken).ConfigureAwait(false);
        return res.Id;
    }

    /// <summary>Keeps or unkeeps a disappearing message in chat and returns the sent message ID.</summary>
    public async Task<string> KeepMessageAsync(MessageReference target, bool keep, CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(target);
        var res = await ReadAsync(HttpMethod.Post, "v1/messages/keep",
            Json(new(target.Chat, target.Id, target.IsFromMe, target.Sender, keep), WireJson.Default.KeepMessageRequest),
            WireJson.Default.MessageIdResult, cancellationToken).ConfigureAwait(false);
        return res.Id;
    }

    /// <summary>Generates a rich link preview through the primary phone.</summary>
    public Task<LinkPreview> GenerateLinkPreviewAsync(string url, LinkPreviewOptions? options = null, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(url);
        return ReadAsync(HttpMethod.Post, "v1/link-preview/generate",
            Json(new(url, options?.TimeoutSeconds, options?.IncludeHqThumbnail, options?.MinimalFallback), WireJson.Default.GeneratePreviewRequest),
            WireJson.Default.LinkPreview, cancellationToken);
    }

    /// <summary>Sends a text message with an automatically generated link preview and returns the sent message ID.</summary>
    public async Task<string> SendTextWithLinkPreviewAsync(string recipient, string text, LinkPreviewOptions? options = null, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(recipient);
        ArgumentException.ThrowIfNullOrWhiteSpace(text);
        var res = await ReadAsync(HttpMethod.Post, "v1/messages/text-with-preview",
            Json(new(recipient, text, options?.TimeoutSeconds, options?.IncludeHqThumbnail, options?.MinimalFallback), WireJson.Default.TextWithPreviewRequest),
            WireJson.Default.MessageIdResult, cancellationToken).ConfigureAwait(false);
        return res.Id;
    }

    /// <summary>Fetches a first-party WhatsApp sticker pack from the CDN.</summary>
    public Task<StickerPack> FetchStickerPackAsync(string packId, string locale = "en", CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(packId);
        return ReadAsync(HttpMethod.Get,
            $"v1/stickers/pack?packId={Uri.EscapeDataString(packId)}&locale={Uri.EscapeDataString(locale)}",
            null, WireJson.Default.StickerPack, cancellationToken);
    }

    /// <summary>Reports a message as spam to WhatsApp.</summary>
    public Task<SpamReportResult> SendSpamReportAsync(SpamReportRequest request, CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(request);
        return ReadAsync(HttpMethod.Post, "v1/reports/spam",
            Json(request, WireJson.Default.SpamReportRequest), WireJson.Default.SpamReportResult, cancellationToken);
    }

    /// <summary>Who a status update would reach now, by the privacy of the account.</summary>
    public Task<StatusAudience> GetStatusAudienceAsync(CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Get, "v1/status-updates/audience", null, WireJson.Default.StatusAudience, cancellationToken);

    private static long Now => DateTimeOffset.UtcNow.ToUnixTimeSeconds();

    private static ByteString Bytes(byte[] value) => ByteString.CopyFrom(value);
}
