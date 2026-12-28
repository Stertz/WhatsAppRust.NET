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

    /// <summary>Accepts a ringing group call invite over signaling.</summary>
    public Task AcceptGroupCallInviteAsync(string callId, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(callId);
        return DoAsync(HttpMethod.Post, "v1/calls/group/accept-invite", Json(new(callId), WireJson.Default.CallIdRequest), cancellationToken);
    }

    /// <summary>Pre-accepts a ringing group call invite over signaling without consuming the offer.</summary>
    public Task PreacceptGroupCallInviteAsync(string callId, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(callId);
        return DoAsync(HttpMethod.Post, "v1/calls/group/preaccept-invite", Json(new(callId), WireJson.Default.CallIdRequest), cancellationToken);
    }

    /// <summary>Admits a waiting-room participant into a call-link call.</summary>
    public Task AdmitWaitingRoomUserAsync(string callId, string callCreator, string userJid, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(callId);
        ArgumentException.ThrowIfNullOrWhiteSpace(callCreator);
        ArgumentException.ThrowIfNullOrWhiteSpace(userJid);
        return DoAsync(HttpMethod.Post, "v1/calls/waiting-room/admit",
            Json(new(callId, callCreator, userJid), WireJson.Default.WaitingUserRequest), cancellationToken);
    }

    /// <summary>Denies a waiting-room participant entry into a call-link call.</summary>
    public Task DenyWaitingRoomUserAsync(string callId, string callCreator, string userJid, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(callId);
        ArgumentException.ThrowIfNullOrWhiteSpace(callCreator);
        ArgumentException.ThrowIfNullOrWhiteSpace(userJid);
        return DoAsync(HttpMethod.Post, "v1/calls/waiting-room/deny",
            Json(new(callId, callCreator, userJid), WireJson.Default.WaitingUserRequest), cancellationToken);
    }

    /// <summary>Sends a keep-alive heartbeat while waiting in a call-link waiting room.</summary>
    public Task SendWaitingRoomHeartbeatAsync(string callId, string callCreator, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(callId);
        ArgumentException.ThrowIfNullOrWhiteSpace(callCreator);
        return DoAsync(HttpMethod.Post, "v1/calls/waiting-room/heartbeat",
            Json(new(callId, callCreator), WireJson.Default.CallRefRequest), cancellationToken);
    }

    /// <summary>Toggles whether host approval is required to join a call-link call.</summary>
    public Task SetCallApprovalRequiredAsync(string callId, string callCreator, bool enabled, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(callId);
        ArgumentException.ThrowIfNullOrWhiteSpace(callCreator);
        return DoAsync(HttpMethod.Put, "v1/calls/approval-required",
            Json(new(callId, callCreator, enabled), WireJson.Default.CallApprovalRequest), cancellationToken);
    }

    /// <summary>Announces mute state over call signaling.</summary>
    public Task AnnounceCallMutedAsync(string callId, string peer, string callCreator, bool muted, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(callId);
        ArgumentException.ThrowIfNullOrWhiteSpace(peer);
        ArgumentException.ThrowIfNullOrWhiteSpace(callCreator);
        return DoAsync(HttpMethod.Post, "v1/calls/muted",
            Json(new(callId, peer, callCreator, muted), WireJson.Default.AnnounceMutedRequest), cancellationToken);
    }

    /// <summary>Raises or lowers hand in a group call.</summary>
    public Task SetCallHandRaisedAsync(string callId, string callCreator, bool raised, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(callId);
        ArgumentException.ThrowIfNullOrWhiteSpace(callCreator);
        return DoAsync(HttpMethod.Post, "v1/calls/hand-raised",
            Json(new(callId, callCreator, raised), WireJson.Default.HandRaisedRequest), cancellationToken);
    }

    /// <summary>Signals screen-sharing start or stop in a group call.</summary>
    public Task SetCallScreenShareAsync(string callId, string callCreator, bool started, uint? screenShareId = null, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(callId);
        ArgumentException.ThrowIfNullOrWhiteSpace(callCreator);
        return DoAsync(HttpMethod.Post, "v1/calls/screen-share",
            Json(new(callId, callCreator, started, screenShareId), WireJson.Default.ScreenShareRequest), cancellationToken);
    }

    /// <summary>Terminates an active call over signaling.</summary>
    public Task TerminateCallAsync(string callId, string peer, string callCreator, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(callId);
        ArgumentException.ThrowIfNullOrWhiteSpace(peer);
        ArgumentException.ThrowIfNullOrWhiteSpace(callCreator);
        return DoAsync(HttpMethod.Post, "v1/calls/terminate",
            Json(new(callId, peer, callCreator), WireJson.Default.TerminateCallRequest), cancellationToken);
    }

    /// <summary>Previews metadata for a reusable WhatsApp call link without joining it.</summary>
    public Task<CallLinkPreview> PreviewCallLinkAsync(string tokenOrUrl, bool video = false, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(tokenOrUrl);
        return ReadAsync(HttpMethod.Get,
            $"v1/calls/link/preview?tokenOrUrl={Uri.EscapeDataString(tokenOrUrl)}&video={(video ? "true" : "false")}",
            null, WireJson.Default.CallLinkPreview, cancellationToken);
    }

    /// <summary>Joins a reusable WhatsApp call link over signaling.</summary>
    public Task<CallLinkJoin> JoinCallLinkAsync(string tokenOrUrl, bool video = false, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(tokenOrUrl);
        return ReadAsync(HttpMethod.Post, "v1/calls/link/join",
            Json(new(tokenOrUrl, video), WireJson.Default.JoinCallLinkRequest), WireJson.Default.CallLinkJoin, cancellationToken);
    }

    /// <summary>Connects media over WebSocket to a reusable WhatsApp call link.</summary>
    public Task<WebSocket> ConnectCallLinkAsync(string tokenOrUrl, bool video = false, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(tokenOrUrl);
        return OpenSocketAsync($"v1/calls/call-link?tokenOrUrl={Uri.EscapeDataString(tokenOrUrl)}&video={(video ? "true" : "false")}", cancellationToken);
    }

    /// <summary>Places an ad-hoc or group-scoped group call over WebSocket media.</summary>
    public Task<WebSocket> PlaceGroupCallAsync(IReadOnlyList<string> targets, string? groupJid = null, bool video = false, CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(targets);
        var path = $"v1/calls/group?targets={Uri.EscapeDataString(string.Join(',', targets))}&video={(video ? "true" : "false")}";
        if (groupJid is not null)
        {
            path += $"&groupJid={Uri.EscapeDataString(groupJid)}";
        }

        return OpenSocketAsync(path, cancellationToken);
    }

    /// <summary>Places a call bound to an existing WhatsApp group by its JID over WebSocket media.</summary>
    public Task<WebSocket> PlaceGroupBoundCallAsync(string groupJid, bool video = false, CancellationToken cancellationToken = default) =>
        OpenSocketAsync($"{At("v1/calls/group-by-id", groupJid)}&video={(video ? "true" : "false")}", cancellationToken);

    /// <summary>Queries the lobby snapshot of a group call or voice chat, or null when no snapshot is returned.</summary>
    public async Task<GroupCallLobby?> QueryCallLobbyAsync(string callId, string callCreator, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(callId);
        ArgumentException.ThrowIfNullOrWhiteSpace(callCreator);
        var path = $"v1/calls/lobby?callId={Uri.EscapeDataString(callId)}&callCreator={Uri.EscapeDataString(callCreator)}";
        using var response = await SendRequestAsync(HttpMethod.Get, path, null, HttpCompletionOption.ResponseContentRead, cancellationToken).ConfigureAwait(false);
        return await System.Net.Http.Json.HttpContentJsonExtensions.ReadFromJsonAsync(response.Content, WireJson.Default.GroupCallLobby, cancellationToken).ConfigureAwait(false);
    }

    /// <summary>Starts a lightweight audio-only voice chat in a group over WebSocket media.</summary>
    /// <param name="groupJid">The group JID.</param>
    /// <param name="targets">Optional specific members to target; when null, starts a whole-group voice chat.</param>
    public Task<WebSocket> StartVoiceChatAsync(string groupJid, IReadOnlyList<string>? targets = null, CancellationToken cancellationToken = default)
    {
        var path = At("v1/calls/voice-chat", groupJid);
        if (targets is not null)
        {
            path += $"&targets={Uri.EscapeDataString(string.Join(',', targets))}";
        }

        return OpenSocketAsync(path, cancellationToken);
    }

    /// <summary>Joins an active lightweight group voice chat without a ringing invitation over WebSocket media.</summary>
    public Task<WebSocket> JoinVoiceChatAsync(string callId, string callCreator, string? groupJid = null, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(callId);
        ArgumentException.ThrowIfNullOrWhiteSpace(callCreator);
        var path = $"v1/calls/voice-chat/join?callId={Uri.EscapeDataString(callId)}&callCreator={Uri.EscapeDataString(callCreator)}";
        if (groupJid is not null)
        {
            path += $"&groupJid={Uri.EscapeDataString(groupJid)}";
        }

        return OpenSocketAsync(path, cancellationToken);
    }
}
