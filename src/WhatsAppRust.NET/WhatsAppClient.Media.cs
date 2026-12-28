using Google.Protobuf;

namespace WhatsAppRust.NET;

public sealed partial class WhatsAppClient
{
    /// <summary>Encrypts and uploads a file, to be named in a message sent with <see cref="SendAsync"/>.</summary>
    public Task<UploadedMedia> UploadAsync(byte[] content, MediaKind kind, CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Post, UploadPath(kind), Binary(content), WireJson.Default.UploadedMedia, cancellationToken);

    /// <summary>Encrypts and uploads a stream, to be named in a message sent with <see cref="SendAsync"/>.</summary>
    public Task<UploadedMedia> UploadAsync(Stream content, MediaKind kind, CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(content);
        return ReadAsync(HttpMethod.Post, UploadPath(kind), new StreamContent(content), WireJson.Default.UploadedMedia, cancellationToken);
    }

    private static string UploadPath(MediaKind kind)
    {
        var name = kind switch
        {
            MediaKind.Image => "Image",
            MediaKind.Video => "Video",
            MediaKind.Audio => "Audio",
            MediaKind.Document => "Document",
            MediaKind.Wallpaper => "Chat%20Wallpaper",
            _ => throw new ArgumentOutOfRangeException(nameof(kind))
        };
        return $"v1/media/upload?type=WhatsApp%20{name}%20Keys";
    }

    /// <summary>Downloads and decrypts the file of a message.</summary>
    /// <param name="media">The part with the file: an ImageMessage, VideoMessage, AudioMessage, DocumentMessage or StickerMessage.</param>
    /// <exception cref="WhatsAppException">404 or 410 when WhatsApp no longer has it: <see cref="RequestMediaAsync"/> asks the phone.</exception>
    public async Task<byte[]> DownloadAsync(IMessage media, CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(media);
        var body = Json(new(media.Descriptor.Name, media.ToByteArray()), WireJson.Default.DownloadRequest);
        using var response = await SendRequestAsync(HttpMethod.Post, "v1/media/download-to-file", body, HttpCompletionOption.ResponseContentRead,
            cancellationToken).ConfigureAwait(false);
        return await response.Content.ReadAsByteArrayAsync(cancellationToken).ConfigureAwait(false);
    }

    /// <summary>Downloads and decrypts the file of a message directly into a destination stream.</summary>
    public async Task DownloadToAsync(IMessage media, Stream destination, CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(media);
        ArgumentNullException.ThrowIfNull(destination);
        var body = Json(new(media.Descriptor.Name, media.ToByteArray()), WireJson.Default.DownloadRequest);
        using var response = await SendRequestAsync(HttpMethod.Post, "v1/media/download-to-file", body, HttpCompletionOption.ResponseHeadersRead,
            cancellationToken).ConfigureAwait(false);
        await response.Content.CopyToAsync(destination, cancellationToken).ConfigureAwait(false);
    }

    /// <summary>Asks the phone to upload again a file WhatsApp no longer has. The new path comes later, as a MediaRetry event.</summary>
    public Task RequestMediaAsync(MessageReference message, byte[] mediaKey, CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(message);
        ArgumentNullException.ThrowIfNull(mediaKey);
        return DoAsync(HttpMethod.Post, "v1/receipts/media-retry",
            Json(new(message.Chat, message.Sender, message.IsFromMe, message.Id, mediaKey), WireJson.Default.MediaRetryRequest), cancellationToken);
    }

    /// <summary>Requests media reupload for multiple messages in a batch and returns each outcome.</summary>
    public Task<MediaRetryOutcome[]> RequestMediaManyAsync(IReadOnlyList<MediaRetryItem> requests, CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(requests);
        var items = requests.Select(x =>
        {
            ArgumentNullException.ThrowIfNull(x);
            return new MediaRetryRequest(x.Message.Chat, x.Message.Sender, x.Message.IsFromMe, x.Message.Id, x.MediaKey);
        }).ToArray();
        return ReadAsync(HttpMethod.Post, "v1/receipts/media-retry/many",
            Json(new(items), WireJson.Default.MediaRetryManyRequest), WireJson.Default.MediaRetryOutcomeArray, cancellationToken);
    }
}
