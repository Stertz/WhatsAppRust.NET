using System.Net;

using WhatsAppRust.NET.Protocol;

namespace WhatsAppRust.NET.Tests;

/// <summary>The events as the bridge writes them: bridge/contract/events.ndjson is made and checked by its own tests.</summary>
public sealed class EventTests
{
    private static readonly WhatsAppEvent[] Contract = [.. File.ReadLines(Path.Combine(AppContext.BaseDirectory, "events.ndjson")).Select(line =>
    {
        using var parsed = System.Text.Json.JsonDocument.Parse(line);
        return new WhatsAppEvent(parsed.RootElement.GetProperty("type").GetString()!, parsed.RootElement.GetProperty("data").Clone());
    })];

    private static CancellationToken Ct => TestContext.Current.CancellationToken;

    [Fact]
    public void MessagesComeWithWhoWroteThemAndWhatTheySay()
    {
        var messages = Contract.Select(x => x.GetMessage()).OfType<IncomingMessage>().ToArray();
        Assert.Equal(5, messages.Length);
        Assert.Equal(("M1", "77@lid", "1555550100000@s.whatsapp.net", "Ana", "Olá"),
            (messages[0].Id, messages[0].Sender, messages[0].Info.SenderAlt, messages[0].Info.PushName, messages[0].Text));
        Assert.Equal(new MessageReference("77@lid", "M1", false), messages[0].Reference);
        // Written on a linked device: who wrote it is the person, without the device.
        Assert.Equal(new MessageReference("444@g.us", "M1", false, "77@lid"), messages[1].Reference);
        Assert.Contains(messages, x => x.Content.PollCreationMessageV3?.Options.Count == 2 && x.Text is null && x.Media is null);
    }

    [Fact]
    public void EachKindIsReadByItsMethodAndOnlyByIt()
    {
        foreach (var received in Contract)
        {
            object?[] read = [received.GetMessage(), received.GetHistory(), received.GetReceipt(), received.GetPresence(),
                received.GetChatPresence(), received.GetCall(), received.GetMediaRetry(), received.GetGroupChange()];
            var known = received.Type is "Message" or "HistorySync" or "Receipt" or "Presence" or "ChatPresence" or "MediaRetry" or "Group" || received.Type.StartsWith("Call", StringComparison.Ordinal);
            Assert.Equal(known ? 1 : 0, read.Count(x => x is not null));
        }

        T[] All<T>(Func<WhatsAppEvent, T?> read) where T : class => [.. Contract.Select(read).OfType<T>()];
        Assert.Equal(["", "read", "read-self", "played"], All(x => x.GetReceipt()).Select(x => x.Type).Order().ToArray(), new SameItems());
        Assert.Equal(["M1"], All(x => x.GetReceipt())[0].MessageIds);
        Assert.Contains(All(x => x.GetChatPresence()), x => x is { State: "composing", Media: "audio" });
        Assert.Contains(All(x => x.GetMediaRetry()), x => x is { MessageId: "M1", DirectPath: "/v/new" });
        Assert.Contains(All(x => x.GetMediaRetry()), x => x.DirectPath is null);
        Assert.All(All(x => x.GetCall()), x => Assert.NotEmpty(x.CallId));
        Assert.Single(All(x => x.GetHistory()));
        Assert.True(Contract.Single(x => x.Type == "Pin").GetProtobuf("Action", SyncActionValue.Types.PinAction.Parser).HasPinned);
    }

    [Fact]
    public void TheTextAndTheFileOfAMessageAreFoundWhateverItsKind()
    {
        (Message Content, string? Text, string? File)[] messages =
        [
            (new() { Conversation = "a" }, "a", null),
            (new() { ExtendedTextMessage = new() { Text = "b" } }, "b", null),
            (new() { ImageMessage = new() { Caption = "c" } }, "c", "ImageMessage"),
            (new() { VideoMessage = new() { Caption = "d" } }, "d", "VideoMessage"),
            (new() { AudioMessage = new() }, null, "AudioMessage"),
            (new() { StickerMessage = new() }, null, "StickerMessage"),
            (new() { DocumentMessage = new() { Caption = "e" } }, "e", "DocumentMessage"),
            // WhatsApp wraps a document that has a caption.
            (new() { DocumentWithCaptionMessage = new() { Message = new() { DocumentMessage = new() { Caption = "f" } } } }, "f", "DocumentMessage"),
            (new() { DocumentWithCaptionMessage = new() }, null, null),
            (new(), null, null)
        ];
        foreach (var (content, text, file) in messages)
        {
            IncomingMessage message = new(new("M1", "77@lid", "77@lid", "", "", false, "", default), content);
            Assert.Equal((text, file), (message.Text, message.Media?.Descriptor.Name));
        }
    }

    [Fact]
    public void AChangeOfAGroupSaysWhoDidWhat()
    {
        var changes = Contract.Select(x => x.GetGroupChange()).OfType<GroupChange>().ToDictionary(x => x.Change);
        Assert.Equal(("444@g.us", "88@lid"), (changes["add"].Jid, changes["add"].By));
        Assert.Equal([new("77@lid", "1555550100000@s.whatsapp.net")], changes["add"].People!);
        Assert.Equal("Só avisos", changes["description"].Text);
        Assert.Equal(86_400u, changes["ephemeral"].Seconds);
        Assert.Contains("announcement", changes.Keys);
        Assert.Equal("Orçamento", Contract.Single(x => x.Type == "Label").GetProtobuf("Action", SyncActionValue.Types.LabelEditAction.Parser).Name);
    }

    [Fact]
    public async Task AnEventIsConfirmedAfterTheHandlerAndRefusedWhenItFails()
    {
        var bridge = new FakeBridge().On("GET /v1/events/handlers", """
            {"handlerId":4}
            {"sequence":1,"type":"Contact","data":{}}
            {"sequence":2,"type":"PushName","data":{}}

            """).On("POST /v1/events/handlers/result", status: HttpStatusCode.NotFound).On("POST /v1/events/handlers/result", status: HttpStatusCode.NoContent);
        List<string> failed = [];

        await Assert.ThrowsAsync<EndOfStreamException>(() => bridge.Client().ListenAsync(
            (received, _) => received.Type == "PushName" ? throw new InvalidOperationException("full") : Task.CompletedTask,
            (received, error) => failed.Add($"{received.Type}: {error.Message}"), Ct));

        Assert.Equal(["PushName: full"], failed);
        Assert.Equal((4, 1, true), Result(1));
        Assert.Equal((4, 2, false), Result(2));
        (int, int, bool) Result(int index) => (bridge.Json(index).GetProperty("handlerId").GetInt32(),
            bridge.Json(index).GetProperty("sequence").GetInt32(), bridge.Json(index).GetProperty("success").GetBoolean());
    }

    [Fact]
    public async Task ListeningStopsWhenCancelledWithoutRefusingTheEvent()
    {
        var bridge = new FakeBridge().On("GET /v1/events/handlers", """
            {"handlerId":4}
            {"sequence":1,"type":"Contact","data":{}}

            """);
        using var stop = CancellationTokenSource.CreateLinkedTokenSource(Ct);
        await Assert.ThrowsAnyAsync<OperationCanceledException>(() => bridge.Client().ListenAsync((_, token) =>
        {
            stop.Cancel();
            token.ThrowIfCancellationRequested();
            return Task.CompletedTask;
        }, cancellationToken: stop.Token));
        Assert.Single(bridge.Asked);
    }

    private sealed class SameItems : IEqualityComparer<string[]>
    {
        public bool Equals(string[]? x, string[]? y) => x!.Order().SequenceEqual(y!.Order());

        public int GetHashCode(string[] value) => 0;
    }
}
