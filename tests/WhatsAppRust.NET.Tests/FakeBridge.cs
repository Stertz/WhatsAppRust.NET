using System.Net;
using System.Text;
using System.Text.Json;

namespace WhatsAppRust.NET.Tests;

/// <summary>Stands in for the bridge: gives the answers it was told to and keeps what was asked.</summary>
internal sealed class FakeBridge : HttpMessageHandler
{
    private readonly Dictionary<string, Queue<(HttpStatusCode Status, byte[] Body)>> _answers = [];

    public List<(string Call, string? Authorization, byte[] Body)> Asked { get; } = [];

    public WhatsAppClient Client() => new(this, new Uri("http://127.0.0.1:8765"), "token");

    /// <summary>The last answer of a call repeats.</summary>
    public FakeBridge On(string call, string body = "", HttpStatusCode status = HttpStatusCode.OK) => On(call, Encoding.UTF8.GetBytes(body), status);

    public FakeBridge On(string call, byte[] body, HttpStatusCode status = HttpStatusCode.OK)
    {
        if (!_answers.TryGetValue(call, out var queue))
        {
            _answers[call] = queue = new();
        }

        queue.Enqueue((status, body));
        return this;
    }

    public JsonElement Json(int index = -1) => JsonDocument.Parse(Asked[index < 0 ? Asked.Count + index : index].Body).RootElement;

    protected override async Task<HttpResponseMessage> SendAsync(HttpRequestMessage request, CancellationToken cancellationToken)
    {
        cancellationToken.ThrowIfCancellationRequested();
        var call = $"{request.Method} {request.RequestUri!.PathAndQuery}";
        Asked.Add((call, request.Headers.Authorization?.ToString(), request.Content is null ? [] : await request.Content.ReadAsByteArrayAsync(cancellationToken)));
        Assert.True(_answers.TryGetValue(call, out var queue), $"The bridge has no answer for {call}.");
        var (status, body) = queue.Count > 1 ? queue.Dequeue() : queue.Peek();
        return new(status) { Content = new ByteArrayContent(body) };
    }
}
