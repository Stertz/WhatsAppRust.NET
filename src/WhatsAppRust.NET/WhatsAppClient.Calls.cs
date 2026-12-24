using System.Net.WebSockets;

namespace WhatsAppRust.NET;

public sealed partial class WhatsAppClient
{
    /// <summary>
    /// Calls a person. The call lasts as long as the socket, which carries its sound and pictures:
    /// see docs/calls.md for the format. A session has one call at a time.
    /// </summary>
    public Task<WebSocket> PlaceCallAsync(string jid, bool video = false, CancellationToken cancellationToken = default) =>
        OpenSocketAsync($"{At("v1/calls/place", jid)}&video={(video ? "true" : "false")}", cancellationToken);

    /// <summary>Answers a call that rings now, by the id of its CallOffer event.</summary>
    public Task<WebSocket> AnswerCallAsync(string callId, bool video = false, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(callId);
        return OpenSocketAsync($"v1/calls/answer?id={Uri.EscapeDataString(callId)}&video={(video ? "true" : "false")}", cancellationToken);
    }

    /// <summary>Makes a link that people open to enter a call.</summary>
    public Task<string> CreateCallLinkAsync(bool video = false, CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Post, "v1/calls/link", Json(new(video), WireJson.Default.CallLinkRequest), WireJson.Default.String, cancellationToken);

    public Task RejectCallAsync(string caller, string callId, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(caller);
        ArgumentException.ThrowIfNullOrWhiteSpace(callId);
        return DoAsync(HttpMethod.Post, "v1/calls/reject", Json(new(caller, callId), WireJson.Default.RejectCallRequest), cancellationToken);
    }
}
