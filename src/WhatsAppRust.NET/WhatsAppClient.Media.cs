using Google.Protobuf;

namespace WhatsAppRust.NET;

public sealed partial class WhatsAppClient
{
    /// <summary>Encrypts and uploads a file, to be named in a message sent with <see cref="SendAsync"/>.</summary>
    public Task<UploadedMedia> UploadAsync(byte[] content, MediaKind kind, CancellationToken cancellationToken = default)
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
        return ReadAsync(HttpMethod.Post, $"v1/media/upload?type=WhatsApp%20{name}%20Keys", Binary(content), WireJson.Default.UploadedMedia, cancellationToken);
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

    /// <summary>Asks the phone to upload again a file WhatsApp no longer has. The new path comes later, as a MediaRetry event.</summary>
    public Task RequestMediaAsync(MessageReference message, byte[] mediaKey, CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(message);
        ArgumentNullException.ThrowIfNull(mediaKey);
        return DoAsync(HttpMethod.Post, "v1/receipts/media-retry",
            Json(new(message.Chat, message.Sender, message.IsFromMe, message.Id, mediaKey), WireJson.Default.MediaRetryRequest), cancellationToken);
    }
}
