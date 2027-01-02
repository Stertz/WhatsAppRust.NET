using System.Net;
using System.Net.Http.Headers;
using System.Net.Http.Json;
using System.Net.WebSockets;
using System.Runtime.CompilerServices;
using System.Text.Json;
using System.Text.Json.Serialization.Metadata;

namespace WhatsAppRust.NET;

/// <summary>
/// Uses the WhatsApp session of a bridge. People, groups and chats are named by their JID, such as
/// <c>15550100@s.whatsapp.net</c> (see <see cref="Jid"/>). Safe for concurrent use.
/// </summary>
public sealed partial class WhatsAppClient : IDisposable
{
    private static readonly TimeSpan AnswersWithin = TimeSpan.FromSeconds(100);

    private readonly HttpClient _http;
    private readonly AuthenticationHeaderValue _authorization;

    /// <summary>Talks to a bridge that something else started. <see cref="WhatsAppBridge"/> starts one and gives its client.</summary>
    public WhatsAppClient(Uri endpoint, string token)
        : this(new SocketsHttpHandler { AllowAutoRedirect = false, UseProxy = false, UseCookies = false }, endpoint, token)
    {
    }

    internal WhatsAppClient(HttpMessageHandler handler, Uri endpoint, string token)
    {
        ArgumentNullException.ThrowIfNull(endpoint);
        ArgumentException.ThrowIfNullOrWhiteSpace(token);
        if (!endpoint.IsAbsoluteUri || endpoint.Scheme != Uri.UriSchemeHttp || !endpoint.IsLoopback || endpoint.PathAndQuery != "/")
        {
            throw new ArgumentException("Use the address the bridge listens on, such as http://127.0.0.1:8765.", nameof(endpoint));
        }

        _authorization = new AuthenticationHeaderValue("Bearer", token);
        _http = new HttpClient(handler) { BaseAddress = endpoint, Timeout = Timeout.InfiniteTimeSpan };
    }

    public void Dispose() => _http.Dispose();

    /// <summary>Whether a number is linked, and whether it is connected now.</summary>
    public Task<ConnectionStatus> GetStatusAsync(CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Get, "v1/status", null, WireJson.Default.ConnectionStatus, cancellationToken);

    /// <summary>
    /// Links a number: each <see cref="PairingState.Code"/> is a QR code to show and scan in the phone, under linked
    /// devices, and the last item says how it ended. After <see cref="PairingState.Success"/> the session is connecting.
    /// After any other end, start the bridge again to try again.
    /// </summary>
    public IAsyncEnumerable<PairingUpdate> PairAsync(CancellationToken cancellationToken = default) => ReadPairingAsync("v1/pair", cancellationToken);

    /// <summary>
    /// Links the number of a phone with a code to type in it, under linked devices, instead of a QR code. The items are the
    /// same of <see cref="PairAsync"/>, with one <see cref="PairingState.Code"/>.
    /// </summary>
    /// <param name="phone">The number with its country code.</param>
    public IAsyncEnumerable<PairingUpdate> PairWithPhoneAsync(string phone, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(phone);
        return ReadPairingAsync($"v1/pair?phone={Uri.EscapeDataString(phone)}", cancellationToken);
    }

    private async IAsyncEnumerable<PairingUpdate> ReadPairingAsync(string path, [EnumeratorCancellation] CancellationToken cancellationToken)
    {
        await foreach (var update in ReadLinesAsync(HttpMethod.Post, path, WireJson.Default.PairingUpdate, cancellationToken).ConfigureAwait(false))
        {
            yield return update;
            if (update.State != PairingState.Code)
            {
                yield break;
            }
        }

        throw new EndOfStreamException("The bridge ended before the number was linked.");
    }

    /// <summary>Connects a number already linked and keeps it connected. It is ready when the status says it is logged in.</summary>
    public Task<ConnectionStatus> ConnectAsync(CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Post, "v1/connect", null, WireJson.Default.ConnectionStatus, cancellationToken);

    /// <summary>Waits until the session can send and receive.</summary>
    /// <exception cref="TimeoutException">It did not connect in time.</exception>
    public async Task WaitUntilReadyAsync(TimeSpan timeout, CancellationToken cancellationToken = default)
    {
        using var limit = CancellationTokenSource.CreateLinkedTokenSource(cancellationToken);
        limit.CancelAfter(timeout);
        try
        {
            while (await GetStatusAsync(limit.Token).ConfigureAwait(false) is not { IsConnected: true, IsLoggedIn: true })
            {
                await Task.Delay(TimeSpan.FromMilliseconds(250), limit.Token).ConfigureAwait(false);
            }
        }
        catch (OperationCanceledException) when (!cancellationToken.IsCancellationRequested)
        {
            throw new TimeoutException("WhatsApp did not connect in time.");
        }
    }

    /// <summary>Removes this device from the account. The bridge ends its session; start it again to link another number.</summary>
    public Task LogoutAsync(CancellationToken cancellationToken = default) =>
        DoAsync(HttpMethod.Post, "v1/session/logout", null, cancellationToken);

    /// <summary>Cancels an in-progress phone-number pairing code flow.</summary>
    public Task CancelPairCodeAsync(CancellationToken cancellationToken = default) =>
        DoAsync(HttpMethod.Post, "v1/pair/cancel", null, cancellationToken);

    /// <summary>Sends passkey pairing confirmation to WhatsApp.</summary>
    public Task SendPasskeyConfirmationAsync(CancellationToken cancellationToken = default) =>
        DoAsync(HttpMethod.Post, "v1/pair/passkey/confirm", null, cancellationToken);

    /// <summary>Submits a WebAuthn passkey assertion response during passkey pairing.</summary>
    public Task SendPasskeyResponseAsync(string assertionJson, byte[] credentialId, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(assertionJson);
        ArgumentNullException.ThrowIfNull(credentialId);
        return DoAsync(HttpMethod.Post, "v1/pair/passkey/respond",
            Json(new(assertionJson, credentialId), WireJson.Default.PasskeyResponseRequest), cancellationToken);
    }

    /// <summary>Returns an on-demand memory usage report of the Rust client.</summary>
    public Task<MemoryReport> GetMemoryReportAsync(CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Get, "v1/diagnostics/memory", null, WireJson.Default.MemoryReport, cancellationToken);

    /// <summary>Returns retained memory and storage footprint across client collections, SQLite storage, transport and HTTP.</summary>
    public Task<ResourceReport> GetResourceReportAsync(CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Get, "v1/diagnostics/resources", null, WireJson.Default.ResourceReport, cancellationToken);

    /// <summary>Returns a single-call health snapshot of the session, including readiness, reachability, stats and resource usage.</summary>
    public Task<SessionHealth> GetHealthAsync(CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Get, "v1/diagnostics/health", null, WireJson.Default.SessionHealth, cancellationToken);

    /// <summary>Returns a snapshot of transport, message and reconnect counters.</summary>
    public Task<ClientStats> GetStatsAsync(CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Get, "v1/diagnostics/stats", null, WireJson.Default.ClientStats, cancellationToken);

    /// <summary>Returns the current transport reachability state of the session.</summary>
    public async Task<ReachabilityState> GetReachabilityAsync(CancellationToken cancellationToken = default) =>
        (await ReadAsync(HttpMethod.Get, "v1/session/reachability", null, WireJson.Default.ReachabilityResponse, cancellationToken).ConfigureAwait(false)).State;

    /// <summary>Pauses the WhatsApp connection until <see cref="ResumeAsync"/> is called.</summary>
    public Task PauseAsync(CancellationToken cancellationToken = default) =>
        DoAsync(HttpMethod.Post, "v1/session/pause", null, cancellationToken);

    /// <summary>Resumes a paused WhatsApp connection.</summary>
    public Task ResumeAsync(CancellationToken cancellationToken = default) =>
        DoAsync(HttpMethod.Post, "v1/session/resume", null, cancellationToken);

    /// <summary>Triggers a reconnect of the WhatsApp session.</summary>
    public Task ReconnectAsync(bool immediately = false, CancellationToken cancellationToken = default) =>
        DoAsync(HttpMethod.Post, "v1/session/reconnect", Json(new(immediately), WireJson.Default.ReconnectRequest), cancellationToken);

    /// <summary>Configures runtime delivery-receipt and history-sync client flags.</summary>
    public Task SetSessionOptionsAsync(bool? forceActiveDeliveryReceipts = null, bool? skipHistorySync = null, CancellationToken cancellationToken = default) =>
        DoAsync(HttpMethod.Put, "v1/session/options",
            Json(new(forceActiveDeliveryReceipts, skipHistorySync), WireJson.Default.SessionOptionsRequest), cancellationToken);

    private static JsonContent Json<T>(T value, JsonTypeInfo<T> type) => JsonContent.Create(value, type);

    private static ByteArrayContent Binary(byte[] content)
    {
        ArgumentNullException.ThrowIfNull(content);
        return new(content);
    }

    private static string At(string path, string jid)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(jid);
        return $"{path}?jid={Uri.EscapeDataString(jid)}";
    }

    private async Task DoAsync(HttpMethod method, string path, HttpContent? body, CancellationToken cancellationToken)
    {
        using var response = await SendRequestAsync(method, path, body, HttpCompletionOption.ResponseContentRead, cancellationToken).ConfigureAwait(false);
    }

    private async Task<T> ReadAsync<T>(HttpMethod method, string path, HttpContent? body, JsonTypeInfo<T> type, CancellationToken cancellationToken)
    {
        using var response = await SendRequestAsync(method, path, body, HttpCompletionOption.ResponseContentRead, cancellationToken).ConfigureAwait(false);
        return await response.Content.ReadFromJsonAsync(type, cancellationToken).ConfigureAwait(false)
            ?? throw new JsonException("The bridge sent an empty answer.");
    }

    private async IAsyncEnumerable<T> ReadLinesAsync<T>(HttpMethod method, string path, JsonTypeInfo<T> type,
        [EnumeratorCancellation] CancellationToken cancellationToken)
    {
        using var response = await SendRequestAsync(method, path, null, HttpCompletionOption.ResponseHeadersRead, cancellationToken).ConfigureAwait(false);
        using var reader = new StreamReader(await response.Content.ReadAsStreamAsync(cancellationToken).ConfigureAwait(false));
        while (await reader.ReadLineAsync(cancellationToken).ConfigureAwait(false) is { } line)
        {
            yield return JsonSerializer.Deserialize(line, type) ?? throw new JsonException("The bridge sent an empty line.");
        }
    }

    private async Task<HttpResponseMessage> SendRequestAsync(HttpMethod method, string path, HttpContent? body,
        HttpCompletionOption completion, CancellationToken cancellationToken)
    {
        using var request = new HttpRequestMessage(method, path) { Content = body };
        request.Headers.Authorization = _authorization;
        using var limit = CancellationTokenSource.CreateLinkedTokenSource(cancellationToken);
        limit.CancelAfter(AnswersWithin);
        HttpResponseMessage response;
        try
        {
            response = await _http.SendAsync(request, completion, limit.Token).ConfigureAwait(false);
        }
        catch (OperationCanceledException) when (!cancellationToken.IsCancellationRequested)
        {
            throw new TimeoutException("The bridge did not answer in time.");
        }

        if (response.IsSuccessStatusCode)
        {
            return response;
        }

        using (response)
        {
            throw new WhatsAppException(response.StatusCode, (await response.Content.ReadAsStringAsync(cancellationToken).ConfigureAwait(false)).Trim());
        }
    }

    private async Task<WebSocket> OpenSocketAsync(string path, CancellationToken cancellationToken)
    {
        var socket = new ClientWebSocket();
        socket.Options.Proxy = null;
        socket.Options.CollectHttpResponseDetails = true;
        socket.Options.SetRequestHeader("Authorization", _authorization.ToString());
        try
        {
            await socket.ConnectAsync(new UriBuilder(new Uri(_http.BaseAddress!, path)) { Scheme = Uri.UriSchemeWs }.Uri, cancellationToken).ConfigureAwait(false);
            return socket;
        }
        catch (WebSocketException) when (socket.HttpStatusCode is not (0 or HttpStatusCode.SwitchingProtocols))
        {
            using (socket)
            {
                throw new WhatsAppException(socket.HttpStatusCode, "The call was refused.");
            }
        }
        catch
        {
            socket.Dispose();
            throw;
        }
    }
}
