using Google.Protobuf;

using WhatsAppRust.NET.Protocol;

namespace WhatsAppRust.NET;

public sealed partial class WhatsAppClient
{
    /// <summary>Leaves a text for WhatsApp to post later. See the other overload.</summary>
    public Task<ScheduledMessage> ScheduleAsync(string to, string text, DateTimeOffset sendAt, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(text);
        return ScheduleAsync(to, new Message { Conversation = text }, sendAt, cancellationToken);
    }

    /// <summary>
    /// Leaves a message for WhatsApp to post later, even with this account offline. Only text, pictures and videos, to a
    /// person or a group, usually from 10 minutes to 14 days ahead. Keep the answer: only it can cancel the message.
    /// </summary>
    /// <exception cref="WhatsAppException">403 when WhatsApp does not offer it to this account; 400 for the time or the kind of message.</exception>
    public async Task<ScheduledMessage> ScheduleAsync(string to, Message message, DateTimeOffset sendAt, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(to);
        ArgumentNullException.ThrowIfNull(message);
        var request = new ScheduleRequest(to, message.ToByteArray(), sendAt.ToUnixTimeSeconds());
        var sent = await ReadAsync(HttpMethod.Post, "v1/messages/scheduled", Json(request, WireJson.Default.ScheduleRequest),
            WireJson.Default.Scheduled, cancellationToken).ConfigureAwait(false);
        return new(new(to, sent.Id, true), sent.KeyId, sent.Key, DateTimeOffset.FromUnixTimeSeconds(request.SendAt), sent.IsConfirmed);
    }

    /// <summary>Takes back a message WhatsApp has not posted yet.</summary>
    public Task CancelScheduledAsync(ScheduledMessage message, CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(message);
        return DoAsync(HttpMethod.Post, "v1/messages/scheduled/cancel",
            Json(new(message.Reference.Chat, message.Reference.Id, message.KeyId), WireJson.Default.CancelScheduledRequest), cancellationToken);
    }
}
