using System.Net;

using Google.Protobuf;

using WhatsAppRust.NET.Protocol;

namespace WhatsAppRust.NET.Tests;

public sealed class ClientTests
{
    private const string Ana = "15550100@s.whatsapp.net", Team = "444@g.us", Private = "77@lid";
    private const string Sent = """{"id":"M9","timestamp":"2026-12-23T10:00:00.000Z"}""";
    private const string Uploaded = """
        {"url":"https://media/1","directPath":"/v/1","mediaKey":"AQ==","fileEncSha256":"Ag==","fileSha256":"Aw==","fileLength":4}
        """;

    private readonly FakeBridge _bridge = new();
    private readonly WhatsAppClient _client;

    public ClientTests() => _client = _bridge.Client();

    private static CancellationToken Ct => TestContext.Current.CancellationToken;

    private static IncomingMessage Received(string chat, string sender, Message content) =>
        new(new("M1", chat, sender, "", "", false, "Ana", DateTimeOffset.UnixEpoch), content);

    private Message SentMessage()
    {
        Assert.Equal("POST /v1/messages/raw", _bridge.Asked[^1].Call);
        return Message.Parser.ParseFrom(_bridge.Json().GetProperty("message").GetBytesFromBase64());
    }

    [Fact]
    public async Task EveryCallCarriesTheTokenAndReadsTheStatus()
    {
        _bridge.On("GET /v1/status", """{"isPaired":true,"isConnected":true,"isLoggedIn":false}""");
        Assert.Equal(new ConnectionStatus(true, true, false), await _client.GetStatusAsync(Ct));
        Assert.Equal("Bearer token", _bridge.Asked[0].Authorization);
    }

    [Theory]
    [InlineData("https://127.0.0.1:1")]
    [InlineData("http://example.com")]
    [InlineData("http://127.0.0.1:1/other")]
    public void OnlyABridgeOnThisMachineIsUsed(string endpoint) => Assert.Throws<ArgumentException>(() => new WhatsAppClient(new Uri(endpoint), "token"));

    [Fact]
    public async Task PairingShowsTheCodesAndEndsWithTheOutcome()
    {
        _bridge.On("POST /v1/pair", """
            {"event":"code","code":"2@a","expiresInSeconds":60,"isTerminal":false}
            {"event":"success","code":null,"expiresInSeconds":null,"isTerminal":true}

            """);
        var updates = await _client.PairAsync(Ct).ToListAsync(Ct);
        Assert.Equal([new(PairingState.Code, "2@a", 60), new(PairingState.Success, null, null)], updates);
    }

    [Fact]
    public async Task PairingThatIsCutShortIsAnError()
    {
        _bridge.On("POST /v1/pair", """{"event":"code","code":"2@a","expiresInSeconds":60}""");
        await Assert.ThrowsAsync<EndOfStreamException>(async () => await _client.PairAsync(Ct).ToListAsync(Ct));
    }

    [Fact]
    public async Task WaitingEndsWhenTheSessionIsReadyOrTheTimeIsOver()
    {
        const string offline = """{"isPaired":true,"isConnected":true,"isLoggedIn":false}""";
        _bridge.On("GET /v1/status", offline).On("GET /v1/status", """{"isPaired":true,"isConnected":true,"isLoggedIn":true}""");
        await _client.WaitUntilReadyAsync(TimeSpan.FromSeconds(20), Ct);
        Assert.Equal(2, _bridge.Asked.Count);

        using var other = new FakeBridge().On("GET /v1/status", offline).Client();
        await Assert.ThrowsAsync<TimeoutException>(() => other.WaitUntilReadyAsync(TimeSpan.FromMilliseconds(50), Ct));
    }

    [Theory]
    [InlineData(HttpStatusCode.Conflict, true, false)]
    [InlineData(HttpStatusCode.ServiceUnavailable, false, false)]
    [InlineData(HttpStatusCode.GatewayTimeout, false, true)]
    [InlineData(HttpStatusCode.BadGateway, false, true)]
    public async Task ARefusalSaysWhetherTheMessageMayHaveLeft(HttpStatusCode status, bool disconnected, bool mayHaveBeenSent)
    {
        _bridge.On("POST /v1/messages/raw", "The reason.\n", status);
        var error = await Assert.ThrowsAsync<WhatsAppException>(() => _client.SendTextAsync(Ana, "oi", cancellationToken: Ct));
        Assert.Equal(("The reason.", status, disconnected, mayHaveBeenSent), (error.Message, error.StatusCode, error.IsDisconnected, error.MayHaveBeenSent));
    }

    [Fact]
    public async Task ATextIsSentAloneOrAsAnAnswer()
    {
        _bridge.On("POST /v1/messages/raw", Sent);
        Assert.Equal(new SentMessage("M9", new(2026, 12, 23, 10, 0, 0, TimeSpan.Zero)), await _client.SendTextAsync(Ana, "oi", cancellationToken: Ct));
        Assert.Equal(new Message { Conversation = "oi" }, SentMessage());
        Assert.Equal(Ana, _bridge.Json().GetProperty("recipient").GetString());

        await _client.SendTextAsync(Team, "sim", Received(Team, "77:3@lid", new() { Conversation = "vamos?" }), Ct);
        var context = SentMessage().ExtendedTextMessage.ContextInfo;
        Assert.Equal(("M1", Private, "vamos?"), (context.StanzaId, context.Participant, context.QuotedMessage.Conversation));
    }

    [Fact]
    public async Task AMessageCanHaveItsIdBeforeItIsSent()
    {
        _bridge.On("POST /v1/messages/generate-id", "\"M5\"").On("POST /v1/messages/raw", Sent);
        var id = await _client.GenerateMessageIdAsync(Ct);
        await _client.SendAsync(Ana, new() { Conversation = "oi" }, id, Ct);
        Assert.Equal("M5", _bridge.Json().GetProperty("options").GetProperty("id").GetString());
    }

    [Fact]
    public async Task FilesAreUploadedAndThenNamedInTheMessage()
    {
        foreach (var kind in Enum.GetNames<MediaKind>())
        {
            _bridge.On($"POST /v1/media/upload?type=WhatsApp%20{kind}%20Keys", Uploaded);
        }

        _bridge.On("POST /v1/messages/raw", Sent);

        await _client.SendImageAsync(Ana, [9], "foto", cancellationToken: Ct);
        Assert.Equal([9], _bridge.Asked[^2].Body);
        var image = SentMessage().ImageMessage;
        Assert.Equal(("https://media/1", "/v/1", "foto", "image/jpeg", 4UL), (image.Url, image.DirectPath, image.Caption, image.Mimetype, image.FileLength));
        Assert.Equal(([1], [2], [3]), (image.MediaKey.ToByteArray(), image.FileEncSha256.ToByteArray(), image.FileSha256.ToByteArray()), new BytesComparer());

        await _client.SendVideoAsync(Ana, [9], cancellationToken: Ct);
        Assert.Equal(("/v/1", false), (SentMessage().VideoMessage.DirectPath, SentMessage().VideoMessage.HasCaption));
        await _client.SendAudioAsync(Ana, [9], voice: true, cancellationToken: Ct);
        Assert.Equal(("audio/ogg; codecs=opus", true), (SentMessage().AudioMessage.Mimetype, SentMessage().AudioMessage.Ptt));
        await _client.SendDocumentAsync(Ana, [9], "nota.pdf", "a nota", "application/pdf", Ct);
        var document = SentMessage().DocumentMessage;
        Assert.Equal(("nota.pdf", "a nota", "application/pdf"), (document.FileName, document.Caption, document.Mimetype));
    }

    [Fact]
    public async Task AMessageIsReactedToEditedAndDeleted()
    {
        _bridge.On("POST /v1/messages/raw", Sent);
        var received = Received(Team, Private, new() { Conversation = "oi" }).Reference;
        await _client.SendReactionAsync(received, "👍", Ct);
        var reaction = SentMessage().ReactionMessage;
        Assert.Equal(("👍", "M1", Team, false, Private), (reaction.Text, reaction.Key.Id, reaction.Key.RemoteJid, reaction.Key.FromMe, reaction.Key.Participant));
        await _client.SendReactionAsync(received, "", Ct);
        Assert.True(SentMessage().ReactionMessage.HasText);

        MessageReference mine = new(Ana, "M2", true);
        await _client.EditTextAsync(mine, "olá", Ct);
        var edit = SentMessage().EditedMessage.Message.ProtocolMessage;
        Assert.Equal((Message.Types.ProtocolMessage.Types.Type.MessageEdit, "olá", "M2", false),
            (edit.Type, edit.EditedMessage.Conversation, edit.Key.Id, edit.Key.HasParticipant));
        await _client.DeleteMessageAsync(mine, Ct);
        var deletion = SentMessage().ProtocolMessage;
        Assert.Equal((Message.Types.ProtocolMessage.Types.Type.Revoke, true, "M2"), (deletion.Type, deletion.HasType, deletion.Key.Id));
    }

    [Fact]
    public async Task AFileIsDownloadedAndAskedAgainFromThePhone()
    {
        _bridge.On("POST /v1/media/download-to-file", [1, 2, 3]).On("POST /v1/receipts/media-retry", status: HttpStatusCode.NoContent);
        var message = Received(Team, Private, new() { ImageMessage = new() { DirectPath = "/v/1" } });
        Assert.Equal([1, 2, 3], await _client.DownloadAsync(message.Media!, Ct));
        Assert.Equal("ImageMessage", _bridge.Json().GetProperty("protobufType").GetString());

        await _client.RequestMediaAsync(message.Reference, new byte[32], Ct);
        Assert.Equal((Team, Private), (_bridge.Json().GetProperty("chatJid").GetString(), _bridge.Json().GetProperty("senderJid").GetString()));
    }

    [Fact]
    public async Task PeopleAreFoundAndDescribed()
    {
        _bridge.On("GET /v1/contacts", """[{"jid":"1@s.whatsapp.net","pushName":"Ana"}]""")
            .On("POST /v1/users/on-whatsapp", """[{"jid":"77@lid","isIn":true,"phoneNumber":"15550100@s.whatsapp.net"}]""")
            .On("POST /v1/users/info", """{"15550100@s.whatsapp.net":{"status":"Oi","businessName":null}}""")
            .On("POST /v1/users/profile-picture", """{"url":"https://p","id":"7"}""").On("POST /v1/users/profile-picture", "", HttpStatusCode.NotFound)
            .On("GET /v1/account", """{"business":true}""").On("GET /v1/privacy", """{"last":"contacts"}""")
            .On("GET /v1/blocked", """[{"jid":"77@lid","phoneNumber":null}]""");
        Assert.Equal([new("1@s.whatsapp.net", null, null, "Ana", null)], await _client.GetContactsAsync(Ct));
        Assert.Equal([new(Private, true, Ana)], await _client.CheckPhonesAsync(["+1 555 0100"], Ct));
        Assert.Equal(new UserInfo("Oi", null), (await _client.GetUsersAsync([Ana], Ct))[Ana]);
        Assert.Equal(new Picture("7", "https://p"), await _client.GetPictureAsync(Ana, true, Ct));
        Assert.True(_bridge.Json().GetProperty("preview").GetBoolean());
        Assert.Null(await _client.GetPictureAsync(Ana, cancellationToken: Ct));
        Assert.True((await _client.GetAccountAsync(Ct)).IsBusiness);
        Assert.Equal("contacts", (await _client.GetPrivacyAsync(Ct))["last"]);
        Assert.Equal([new(Private, null)], await _client.GetBlockedAsync(Ct));
    }

    [Fact]
    public async Task GroupsAreReadAndChanged()
    {
        const string group = """{"jid":"444@g.us","name":"Obra","topic":null,"participants":[{"jid":"77@lid","phoneNumber":null,"isAdmin":true,"isSuperAdmin":false}]}""";
        _bridge.On("GET /v1/groups", $"[{group}]").On("GET /v1/groups/info?jid=444%40g.us", group).On("POST /v1/groups", group)
            .On("POST /v1/groups/participants?jid=444%40g.us", """[{"jid":"77@lid","phoneNumber":null,"error":403}]""");
        Assert.Equal("Obra", Assert.Single(await _client.GetGroupsAsync(Ct)).Name);
        Assert.Equal([new(Private, null, true, false)], (await _client.GetGroupAsync(Team, Ct)).Participants);
        await _client.CreateGroupAsync("Obra", [Ana], Ct);
        Assert.Equal(Ana, _bridge.Json().GetProperty("participants")[0].GetString());
        foreach (var action in Enum.GetValues<ParticipantAction>())
        {
            Assert.Equal([new(Private, null, 403)], await _client.ChangeParticipantsAsync(Team, [Private], action, Ct));
            Assert.Equal(action.ToString().ToLowerInvariant(), _bridge.Json().GetProperty("action").GetString());
        }
    }

    // The operations that only say they were done: where each one goes and with what.
    [Fact]
    public async Task EveryOtherOperationReachesItsPlaceInTheBridge()
    {
        MessageReference poll = new(Team, "P1", false, Private);
        (string Call, string Body, Func<Task> Do)[] operations =
        [
            ("POST /v1/session/logout", "", () => _client.LogoutAsync(Ct)),
            ("POST /v1/messages/read", """{"chatJid":"444@g.us","senderJid":"77@lid","ids":["M1"]}""", () => _client.MarkReadAsync(Team, ["M1"], Private, Ct)),
            ("POST /v1/polls/vote", """{"chatJid":"444@g.us","id":"P1","creatorJid":"77@lid","secret":"AQ==","options":["Sim"]}""", () => _client.VotePollAsync(poll, [1], ["Sim"], Ct)),
            ("POST /v1/history/request", """{"chatJid":"444@g.us","id":"P1","isFromMe":false,"timestamp":"1970-01-01T00:00:00+00:00","count":20}""", () => _client.RequestHistoryAsync(poll, DateTimeOffset.UnixEpoch, 20, Ct)),
            ("POST /v1/users/presence/subscribe", """{"jid":"77@lid"}""", () => _client.SubscribePresenceAsync(Private, Ct)),
            ("POST /v1/presence", """{"state":"available"}""", () => _client.SetPresenceAsync(true, Ct)),
            ("POST /v1/presence", """{"state":"unavailable"}""", () => _client.SetPresenceAsync(false, Ct)),
            ("POST /v1/chats/presence", """{"chatJid":"77@lid","state":"composing","media":""}""", () => _client.SetTypingAsync(Private, TypingState.Typing, Ct)),
            ("POST /v1/chats/presence", """{"chatJid":"77@lid","state":"composing","media":"audio"}""", () => _client.SetTypingAsync(Private, TypingState.Recording, Ct)),
            ("POST /v1/chats/presence", """{"chatJid":"77@lid","state":"paused","media":""}""", () => _client.SetTypingAsync(Private, TypingState.Paused, Ct)),
            ("PUT /v1/profile/photo", "jpeg", () => _client.SetProfilePictureAsync("jpeg"u8.ToArray(), Ct)),
            ("PUT /v1/groups/photo?jid=444%40g.us", "jpeg", () => _client.SetGroupPictureAsync(Team, "jpeg"u8.ToArray(), Ct)),
            ("POST /v1/groups/leave", """{"jid":"444@g.us"}""", () => _client.LeaveGroupAsync(Team, Ct)),
            ("PUT /v1/privacy", """{"category":"last","value":"none"}""", () => _client.SetPrivacyAsync("last", "none", Ct)),
            ("PUT /v1/blocked", """{"jid":"77@lid","blocked":true}""", () => _client.SetBlockedAsync(Private, true, Ct)),
            ("POST /v1/app-state/fetch", """{"name":"regular_low","fullSync":true}""", () => _client.FetchAppStateAsync("regular_low", true, Ct)),
            ("POST /v1/app-state/recover", """{"name":"regular_low","fullSync":false}""", () => _client.RecoverAppStateAsync("regular_low", Ct)),
            ("POST /v1/app-state/send", """{"type":"regular_low","mutations":[{"index":["pin_v1","77@lid"],"version":5,"value":"CAE="}]}""", () => _client.SendAppStateAsync("regular_low", [new(["pin_v1", Private], 5, [8, 1])], Ct)),
            ("POST /v1/calls/reject", """{"callerJid":"77@lid","callId":"C1"}""", () => _client.RejectCallAsync(Private, "C1", Ct))
        ];
        foreach (var (call, body, run) in operations)
        {
            _bridge.On(call, status: HttpStatusCode.NoContent);
            await run();
            Assert.Equal((call, body), (_bridge.Asked[^1].Call, System.Text.Encoding.UTF8.GetString(_bridge.Asked[^1].Body)));
        }

        _bridge.On("GET /v1/status-updates/audience", """{"who":"except","people":12,"known":true}""").On("POST /v1/connect", """{"isPaired":true}""");
        Assert.Equal(new StatusAudience("except", 12, true), await _client.GetStatusAudienceAsync(Ct));
        Assert.True((await _client.ConnectAsync(Ct)).IsPaired);
    }

    [Fact]
    public void PhonesAndGroupsHaveTheirAddresses()
    {
        Assert.Equal(Ana, Jid.FromPhone("+1 555-0100"));
        Assert.Throws<ArgumentException>(() => Jid.FromPhone("ana"));
        Assert.True(Jid.IsGroup(Team));
        Assert.False(Jid.IsGroup(Ana));
    }

    private sealed class BytesComparer : IEqualityComparer<(byte[], byte[], byte[])>
    {
        public bool Equals((byte[], byte[], byte[]) x, (byte[], byte[], byte[]) y) =>
            x.Item1.SequenceEqual(y.Item1) && x.Item2.SequenceEqual(y.Item2) && x.Item3.SequenceEqual(y.Item3);

        public int GetHashCode((byte[], byte[], byte[]) value) => 0;
    }
}
