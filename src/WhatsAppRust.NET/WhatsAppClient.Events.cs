using System.Net;

namespace WhatsAppRust.NET;

public sealed partial class WhatsAppClient
{
    /// <summary>
    /// Receives everything that happens in the session, in order and one at a time, until it is cancelled. WhatsApp is only
    /// told that a message arrived after the handler finished with it, so nothing is lost while the application is down.
    /// A handler that throws gets the event again, twice at most: it must tolerate repeated events.
    /// One listener per session: a new one takes the place of the other.
    /// </summary>
    /// <param name="onError">Told of what the handler threw.</param>
    /// <exception cref="EndOfStreamException">The bridge ended, or another listener took over.</exception>
    public async Task ListenAsync(Func<WhatsAppEvent, CancellationToken, Task> handler, Action<WhatsAppEvent, Exception>? onError = null,
        CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(handler);
        uint subscription = 0;
        await foreach (var frame in ReadLinesAsync(HttpMethod.Get, "v1/events/handlers", WireJson.Default.EventFrame, cancellationToken).ConfigureAwait(false))
        {
            if (frame.Type is null)
            {
                subscription = frame.HandlerId;
                continue;
            }

            var received = new WhatsAppEvent(frame.Type, frame.Data);
            var stored = true;
            try
            {
                await handler(received, cancellationToken).ConfigureAwait(false);
            }
            catch (Exception error) when (!cancellationToken.IsCancellationRequested)
            {
                stored = false;
                onError?.Invoke(received, error);
            }

            try
            {
                await DoAsync(HttpMethod.Post, "v1/events/handlers/result",
                    Json(new(subscription, frame.Sequence, stored), WireJson.Default.EventResult), cancellationToken).ConfigureAwait(false);
            }
            catch (WhatsAppException error) when (error.StatusCode == HttpStatusCode.NotFound)
            {
                // The handler took more than two minutes: the bridge offers the event again.
            }
        }

        throw new EndOfStreamException("The bridge ended the events.");
    }
}
