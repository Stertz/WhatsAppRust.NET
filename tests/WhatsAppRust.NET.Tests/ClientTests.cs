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
            .On("GET /v1/blocked", """[{"jid":"77@lid","phoneNumber":null},{"jid":"77@lid","phoneNumber":null,"username":"ana","blockedAt":"2025-12-23T14:26:40.000Z"}]""");
        Assert.Equal([new("1@s.whatsapp.net", null, null, "Ana", null)], await _client.GetContactsAsync(Ct));
        Assert.Equal([new(Private, true, Ana)], await _client.CheckPhonesAsync(["+1 555 0100"], Ct));
        Assert.Equal(new UserInfo("Oi", null), (await _client.GetUsersAsync([Ana], Ct))[Ana]);
        Assert.Equal(new Picture("7", "https://p"), await _client.GetPictureAsync(Ana, true, Ct));
        Assert.True(_bridge.Json().GetProperty("preview").GetBoolean());
        Assert.Null(await _client.GetPictureAsync(Ana, cancellationToken: Ct));
        Assert.True((await _client.GetAccountAsync(Ct)).IsBusiness);
        Assert.Equal("contacts", (await _client.GetPrivacyAsync(Ct))["last"]);
        Assert.Equal([new(Private, null), new(Private, null, "ana", DateTimeOffset.FromUnixTimeSeconds(1_766_500_000))], await _client.GetBlockedAsync(Ct));
    }

    [Fact]
    public async Task AGroupSaysItsSettings()
    {
        _bridge.On("GET /v1/groups/info?jid=444%40g.us", """
            {"jid":"444@g.us","name":"Obra","topic":null,"participants":[],"onlyAdminsSend":true,"onlyAdminsEdit":true,"onlyAdminsAdd":null,"adminsApprove":true,"disappearingSeconds":86400}
            """);
        var group = await _client.GetGroupAsync(Team, Ct);
        Assert.Equal((true, true, (bool?)null, true, 86400u),
            (group.OnlyAdminsSend, group.OnlyAdminsEdit, group.OnlyAdminsAdd, group.AdminsApprove, group.DisappearingSeconds));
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

    [Fact]
    public async Task ANumberIsLinkedWithACodeToType()
    {
        _bridge.On("POST /v1/pair?phone=%2B1%20555%200100", """
            {"event":"code","code":"ABCD1234","expiresInSeconds":180}
            {"event":"timeout","code":null,"expiresInSeconds":null}

            """);
        var updates = await _client.PairWithPhoneAsync("+1 555 0100", Ct).ToListAsync(Ct);
        Assert.Equal([new(PairingState.Code, "ABCD1234", 180), new(PairingState.Timeout, null, null)], updates);
    }

    [Fact]
    public async Task APollIsCreatedAndItsVotesAreRead()
    {
        _bridge.On("POST /v1/messages/raw", Sent);
        var poll = await _client.CreatePollAsync(Team, "Vamos?", ["Sim", "Não"], cancellationToken: Ct);
        var sent = SentMessage();
        Assert.Equal(("Vamos?", 1u, 32), (sent.PollCreationMessageV3.Name, sent.PollCreationMessageV3.SelectableOptionsCount, poll.Secret.Length));
        Assert.Equal(poll.Secret, sent.MessageContextInfo.MessageSecret.ToByteArray());
        Assert.Equal(new MessageReference(Team, "M9", true), poll.Reference);
        await _client.CreatePollAsync(Team, "Quais?", ["A", "B", "C"], 2, Ct);
        Assert.Equal(["A", "B", "C"], SentMessage().PollCreationMessage.Options.Select(x => x.OptionName));
        await Assert.ThrowsAsync<ArgumentException>(() => _client.CreatePollAsync(Team, "Vamos?", ["Sim", "Sim"], cancellationToken: Ct));
        await Assert.ThrowsAsync<ArgumentOutOfRangeException>(() => _client.CreatePollAsync(Team, "Vamos?", ["Sim", "Não"], 3, Ct));

        // The SHA-256 of "Não".
        var hash = Convert.ToBase64String(System.Security.Cryptography.SHA256.HashData("Não"u8));
        _bridge.On("POST /v1/polls/open-vote", $"""["{hash}"]""");
        var vote = Received(Team, "77:3@lid", new() { PollUpdateMessage = new() { Vote = new() { EncPayload = ByteString.CopyFrom(1), EncIv = ByteString.CopyFrom(2) } } });
        Assert.Equal(["Não"], await _client.OpenVoteAsync(poll, vote, Ct));
        Assert.Equal((System.Text.Json.JsonValueKind.Null, Private), (_bridge.Json().GetProperty("creatorJid").ValueKind, _bridge.Json().GetProperty("voterJid").GetString()));
        await Assert.ThrowsAsync<ArgumentException>(() => _client.OpenVoteAsync(poll, Received(Team, Private, new()), Ct));

        var quiz = await _client.CreateQuizAsync(Team, "2+2?", ["3", "4"], 1, Ct);
        var sentQuiz = SentMessage().PollCreationMessageV3;
        Assert.Equal((Message.Types.PollType.Quiz, "4", Convert.ToHexStringLower(System.Security.Cryptography.SHA256.HashData("4"u8))),
            (sentQuiz.PollType, sentQuiz.CorrectAnswer.OptionName, sentQuiz.CorrectAnswer.OptionHash));
        await Assert.ThrowsAsync<ArgumentOutOfRangeException>(() => _client.CreateQuizAsync(Team, "2+2?", ["3", "4"], 2, Ct));

        _bridge.On("POST /v1/polls/aggregate-votes", """[{"name":"Sim","voters":[]},{"name":"Não","voters":["77@lid"]}]""");
        var tallies = await _client.AggregateVotesAsync(poll, [vote], Ct);
        Assert.Equal([new("Sim", []), new("Não", [Private])], tallies, new PollVotesComparer());
        await Assert.ThrowsAsync<ArgumentException>(() => _client.AggregateVotesAsync(poll, [Received(Team, Private, new())], Ct));
    }

    // In a chat with one person the reference does not repeat who wrote it: the vote was made as if the account had created the poll.
    [Fact]
    public async Task AVoteInAPollOfThePersonOfTheChatNamesWhoCreatedIt()
    {
        _bridge.On("POST /v1/polls/vote", status: HttpStatusCode.NoContent);
        var content = new Message { PollCreationMessageV3 = new(), MessageContextInfo = new() { MessageSecret = ByteString.CopyFrom(new byte[32]) } };
        content.PollCreationMessageV3.Options.Add(new Message.Types.PollCreationMessage.Types.Option { OptionName = "Sim" });
        var poll = Received(Ana, Ana, content).GetPoll();
        Assert.NotNull(poll);
        await _client.VotePollAsync(poll, ["Sim"], Ct);
        Assert.Equal(Ana, _bridge.Json().GetProperty("creatorJid").GetString());
        Assert.Null(Received(Ana, Ana, new()).GetPoll());
    }

    [Fact]
    public async Task MessagesArePinnedForwardedAndMadeToDisappear()
    {
        _bridge.On("POST /v1/messages/raw", Sent).On("POST /v1/media/upload?type=WhatsApp%20Image%20Keys", Uploaded);
        MessageReference message = new(Team, "M1", false, Private);
        await _client.PinMessageAsync(message, TimeSpan.FromDays(7), Ct);
        Assert.Equal((Message.Types.PinInChatMessage.Types.Type.PinForAll, "M1", 604_800u),
            (SentMessage().PinInChatMessage.Type, SentMessage().PinInChatMessage.Key.Id, SentMessage().MessageContextInfo.MessageAddOnDurationInSecs));
        await _client.UnpinMessageAsync(message, Ct);
        Assert.Equal(Message.Types.PinInChatMessage.Types.Type.UnpinForAll, SentMessage().PinInChatMessage.Type);
        await Assert.ThrowsAsync<ArgumentOutOfRangeException>(() => _client.PinMessageAsync(message, TimeSpan.FromDays(2), Ct));

        await _client.ForwardAsync(Ana, new() { Conversation = "oi" }, Ct);
        Assert.True(_bridge.Json().GetProperty("options").GetProperty("forward").GetBoolean());

        await _client.SetDisappearingAsync(Ana, TimeSpan.FromDays(1), Ct);
        Assert.Equal((Message.Types.ProtocolMessage.Types.Type.EphemeralSetting, 86_400u), (SentMessage().ProtocolMessage.Type, SentMessage().ProtocolMessage.EphemeralExpiration));
        await Assert.ThrowsAsync<ArgumentException>(() => _client.SetDisappearingAsync(Team, TimeSpan.Zero, Ct));

        await _client.SendLocationAsync(Ana, -30.5, -51.2, "Loja", "Rua 1", Ct);
        Assert.Equal((-30.5, -51.2, "Loja"), (SentMessage().LocationMessage.DegreesLatitude, SentMessage().LocationMessage.DegreesLongitude, SentMessage().LocationMessage.Name));
        await _client.SendStickerAsync(Ana, [9], true, Ct);
        Assert.Equal(("image/webp", true, "/v/1"), (SentMessage().StickerMessage.Mimetype, SentMessage().StickerMessage.IsAnimated, SentMessage().StickerMessage.DirectPath));
    }

    [Fact]
    public async Task AMessageIsLeftForLaterAndTakenBack()
    {
        _bridge.On("POST /v1/messages/scheduled", """{"id":"M9","keyId":"K1","key":"AQI=","isConfirmed":true}""")
            .On("POST /v1/messages/scheduled/cancel", status: HttpStatusCode.NoContent);
        var at = new DateTimeOffset(2030, 1, 2, 3, 4, 5, 600, TimeSpan.FromHours(-3));
        var scheduled = await _client.ScheduleAsync(Team, "Bom dia", at, Ct);
        var request = _bridge.Json();
        Assert.Equal((Team, at.ToUnixTimeSeconds()), (request.GetProperty("recipient").GetString(), request.GetProperty("sendAt").GetInt64()));
        Assert.Equal("Bom dia", Message.Parser.ParseFrom(request.GetProperty("message").GetBytesFromBase64()).Conversation);
        Assert.Equal((new MessageReference(Team, "M9", true), "K1", true), (scheduled.Reference, scheduled.KeyId, scheduled.IsConfirmed));
        Assert.Equal(at.AddMilliseconds(-600), scheduled.SendAt);
        Assert.Equal([1, 2], scheduled.Key);
        await _client.CancelScheduledAsync(scheduled, Ct);
        Assert.Equal("""{"chatJid":"444@g.us","id":"M9","keyId":"K1"}""", _bridge.Json().GetRawText());
    }

    [Fact]
    public async Task TheThemeOfAChatIsChangedForEveryone()
    {
        _bridge.On("POST /v1/messages/raw", Sent).On("POST /v1/media/upload?type=WhatsApp%20Chat%20Wallpaper%20Keys", Uploaded);
        Message.Types.ChatThemeSetting Theme()
        {
            Assert.Equal(Message.Types.ProtocolMessage.Types.Type.ChatThemeSetting, SentMessage().ProtocolMessage.Type);
            Assert.True(SentMessage().ProtocolMessage.ChatThemeSetting.SettingTimestampMs > 0);
            return SentMessage().ProtocolMessage.ChatThemeSetting;
        }

        await _client.SetThemeAsync(Team, "Royal-Blue@Tonal", Wallpaper.Stock("00002", 0.5f), Ct);
        Assert.Equal(("Royal-Blue@Tonal", "00002", 0.5f), (Theme().ColorSchemeId, Theme().StockImage.StockImageId, Theme().StockImage.DimLevel));
        await _client.SetThemeAsync(Ana, null, Wallpaper.Color(0xFFFFFFFF, 0xFF000000), Ct);
        Assert.Equal((false, 0xFFFFFFFF, 0xFF000000), (Theme().HasColorSchemeId, Theme().SolidColor.BackgroundLightArgb, Theme().SolidColor.BackgroundDarkArgb));
        await _client.SetThemeAsync(Private, null, Wallpaper.Animated("7"), Ct);
        Assert.Equal("7", Theme().AnimatedWallpaper.AnimatedWallpaperId);
        await _client.SetThemeAsync(Private, null, Wallpaper.Usual(false), Ct);
        Assert.False(Theme().DefaultWallpaper.IsDoodleEnabled);
        await _client.SetThemePictureAsync(Ana, [9], dim: 0.2f, cancellationToken: Ct);
        Assert.Equal(("/v/1", 0.2f), (Theme().CustomImage.DirectPath, Theme().CustomImage.DimLevel));
        await _client.ClearThemeAsync(Ana, Ct);
        Assert.True(Theme().ClearTheme);

        await Assert.ThrowsAsync<ArgumentException>(() => _client.SetThemeAsync(Ana, " ", cancellationToken: Ct));
        await Assert.ThrowsAsync<ArgumentException>(() => _client.ClearThemeAsync("1@newsletter", Ct));
        await Assert.ThrowsAsync<ArgumentOutOfRangeException>(() => _client.SetThemePictureAsync(Ana, [9], dim: 2, cancellationToken: Ct));
        Assert.Throws<ArgumentOutOfRangeException>(() => Wallpaper.Stock("1", float.NaN));
    }

    [Fact]
    public async Task TheLimitsOfTheAccountAreRead()
    {
        _bridge.On("GET /v1/account/restriction", """{"isActive":false,"kind":null,"endsAt":null}""")
            .On("GET /v1/account/new-chats", """{"status":"FIRST_WARNING","limit":100,"used":80,"startedAt":null,"endsAt":"1970-01-01T00:00:00+00:00"}""");
        Assert.Equal(new AccountRestriction(false, null, null), await _client.GetRestrictionAsync(Ct));
        var limit = await _client.GetNewChatLimitAsync(Ct);
        Assert.Equal(("FIRST_WARNING", 20ul, DateTimeOffset.UnixEpoch), (limit.Status, limit.Remaining, limit.EndsAt));
        Assert.Equal(0ul, (limit with { Used = 120 }).Remaining);
        Assert.Null((limit with { Limit = null }).Remaining);
    }

    [Fact]
    public async Task InvitationsAndBusinessesAreRead()
    {
        _bridge.On("GET /v1/groups/invite?jid=444%40g.us", "\"https://chat.whatsapp.com/A\"").On("POST /v1/groups/invite?jid=444%40g.us", "\"https://chat.whatsapp.com/B\"")
            .On("GET /v1/groups/invite/info?code=A", """{"jid":"444@g.us","name":"Obra","topic":null,"participants":[]}""")
            .On("POST /v1/groups/join", """{"jid":"444@g.us","waitsApproval":true}""")
            .On("GET /v1/groups/requests?jid=444%40g.us", """[{"jid":"77@lid","requestedAt":"1970-01-01T00:00:00+00:00"}]""")
            .On("POST /v1/groups/requests?jid=444%40g.us", """[{"jid":"77@lid","phoneNumber":null,"error":0}]""")
            .On("POST /v1/calls/link", "\"https://call.whatsapp.com/voice/A\"")
            .On("GET /v1/profile", """{"phoneNumber":"15550100@s.whatsapp.net","lid":"77@lid","name":"Ana"}""")
            .On("GET /v1/labels", """[{"id":"4","name":"Novo","color":3,"chats":["77@lid"]}]""")
            .On("GET /v1/business/profile?jid=77%40lid", """{"description":"Loja","email":null,"websites":["https://l"],"categories":["Moda"],"address":null,"timeZone":null,"hours":[{"day":"mon","mode":"specific_hours","opensAtMinute":480,"closesAtMinute":1080}]}""")
            .On("GET /v1/business/profile?jid=1%40lid", "", HttpStatusCode.NotFound)
            .On("GET /v1/business/catalog?jid=77%40lid&after=p%2F2", """{"products":[{"id":"1","code":"X","name":"Camisa","description":null,"url":null,"price":{"thousandths":19900,"currency":"BRL"},"salePrice":null,"isHidden":false,"images":["https://i"]}],"after":null}""");
        Assert.Equal("https://chat.whatsapp.com/A", await _client.GetInviteLinkAsync(Team, Ct));
        Assert.Equal("https://chat.whatsapp.com/B", await _client.ResetInviteLinkAsync(Team, Ct));
        Assert.Equal("Obra", (await _client.GetInvitedGroupAsync("A", Ct)).Name);
        Assert.Equal(new JoinedGroup(Team, true), await _client.JoinGroupAsync("A", Ct));
        Assert.Equal([new(Private, DateTimeOffset.UnixEpoch)], await _client.GetMembershipRequestsAsync(Team, Ct));
        Assert.Equal([new(Private, null, 0)], await _client.AnswerMembershipRequestsAsync(Team, [Private], true, Ct));
        Assert.Equal("https://call.whatsapp.com/voice/A", await _client.CreateCallLinkAsync(cancellationToken: Ct));
        Assert.Equal(new Profile(Ana, Private, "Ana"), await _client.GetProfileAsync(Ct));
        Assert.Equal([Private], Assert.Single(await _client.GetLabelsAsync(Ct)).Chats);
        Assert.Equal(new BusinessHours("mon", "specific_hours", 480, 1080), Assert.Single((await _client.GetBusinessProfileAsync(Private, Ct))!.Hours));
        Assert.Null(await _client.GetBusinessProfileAsync("1@lid", Ct));
        var product = Assert.Single((await _client.GetCatalogAsync(Private, "p/2", Ct)).Products);
        Assert.Equal(("Camisa", 19.9m, "BRL"), (product.Name, product.Price!.Amount, product.Price.Currency));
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
            ("POST /v1/messages/played", """{"chatJid":"77@lid","senderJid":"","ids":["M1"]}""", () => _client.MarkPlayedAsync(Private, ["M1"], cancellationToken: Ct)),
            ("PUT /v1/groups/settings?jid=444%40g.us", """{"name":"Obra","onlyAdminsSend":true}""", () => _client.ChangeGroupAsync(Team, new() { Name = "Obra", OnlyAdminsSend = true }, Ct)),
            ("DELETE /v1/groups/photo?jid=444%40g.us", "", () => _client.RemoveGroupPictureAsync(Team, Ct)),
            ("PUT /v1/profile/name", """{"text":"Ana"}""", () => _client.SetNameAsync("Ana", Ct)),
            ("PUT /v1/profile/about", """{"text":""}""", () => _client.SetAboutAsync("", Ct)),
            ("DELETE /v1/profile/photo", "", () => _client.RemoveProfilePictureAsync(Ct)),
            ("PUT /v1/profile/disappearing", """{"seconds":86400}""", () => _client.SetDefaultDisappearingAsync(TimeSpan.FromDays(1), Ct)),
            ("PUT /v1/contacts", """{"jid":"15550100@s.whatsapp.net","fullName":"Ana","firstName":null,"onPhone":true}""", () => _client.SaveContactAsync(Ana, "Ana", onPhone: true, cancellationToken: Ct)),
            ("DELETE /v1/contacts?jid=15550100%40s.whatsapp.net", "", () => _client.RemoveContactAsync(Ana, Ct)),
            ("POST /v1/users/presence/unsubscribe", """{"jid":"77@lid"}""", () => _client.UnsubscribePresenceAsync(Private, Ct)),
            ("PUT /v1/labels", """{"id":"4","name":"Novo","color":3}""", () => _client.SaveLabelAsync("4", "Novo", 3, Ct)),
            ("DELETE /v1/labels?id=4", "", () => _client.DeleteLabelAsync("4", Ct)),
            ("PUT /v1/labels/use", """{"id":"4","chatJid":"77@lid","messageId":"M1","on":true}""", () => _client.SetLabelAsync("4", Private, true, "M1", Ct)),
            ("PUT /v1/quick-replies", """{"id":"1","shortcut":"oi","message":"Hello","keywords":[]}""", () => _client.SaveQuickReplyAsync("1", "oi", "Hello", cancellationToken: Ct)),
            ("DELETE /v1/quick-replies?id=1", "", () => _client.DeleteQuickReplyAsync("1", Ct)),
            ("POST /v1/calls/reject", """{"callerJid":"77@lid","callId":"C1"}""", () => _client.RejectCallAsync(Private, "C1", Ct)),
            ("PUT /v1/profile/text-status", """{"text":"Busy","emoji":"\uD83D\uDCBB","expiresInSeconds":3600}""", () => _client.SetTextStatusAsync("Busy", "💻", TimeSpan.FromHours(1), Ct)),
            ("PUT /v1/profile/text-status", """{"text":"Busy","emoji":null,"expiresInSeconds":null}""", () => _client.SetTextStatusAsync("Busy", cancellationToken: Ct)),
            ("DELETE /v1/profile/text-status", "", () => _client.ClearTextStatusAsync(Ct)),
            ("PUT /v1/settings/link-previews", """{"disabled":true}""", () => _client.SetLinkPreviewsDisabledAsync(true, Ct)),
            ("PUT /v1/settings/keep-archived", """{"keep":true}""", () => _client.SetKeepChatsArchivedAsync(true, Ct)),
            ("PUT /v1/favorites", """{"chats":["15550100@s.whatsapp.net","444@g.us"]}""", () => _client.SetFavoritesAsync([Ana, Team], Ct)),
            ("POST /v1/chats/clear", """{"jid":"15550100@s.whatsapp.net","deleteStarred":true,"deleteMedia":true}""", () => _client.ClearChatAsync(Ana, true, true, Ct)),
            ("POST /v1/chats/delete", """{"jid":"15550100@s.whatsapp.net","deleteMedia":false}""", () => _client.DeleteChatAsync(Ana, false, Ct)),
            ("PUT /v1/chats/lock", """{"jid":"15550100@s.whatsapp.net","locked":true}""", () => _client.SetChatLockedAsync(Ana, true, Ct)),
            ("PUT /v1/status-updates/mute", """{"jid":"15550100@s.whatsapp.net","muted":true}""", () => _client.SetStatusMutedAsync(Ana, true, Ct)),
            ("POST /v1/communities/leave", """{"jid":"444@g.us"}""", () => _client.LeaveCommunityAsync(Team, Ct)),
            ("PUT /v1/communities/suggestions", """{"jid":"444@g.us","enabled":true}""", () => _client.SetCommunitySubgroupSuggestionsAsync(Team, true, Ct))
        ];
        foreach (var (call, body, run) in operations)
        {
            _bridge.On(call, status: HttpStatusCode.NoContent);
            await run();
            Assert.Equal((call, body), (_bridge.Asked[^1].Call, System.Text.Encoding.UTF8.GetString(_bridge.Asked[^1].Body)));
        }

        await Assert.ThrowsAsync<ArgumentException>(() => _client.SetTextStatusAsync(" ", cancellationToken: Ct));
        await Assert.ThrowsAsync<ArgumentOutOfRangeException>(() => _client.SetTextStatusAsync("Hi", expiresAfter: TimeSpan.Zero, cancellationToken: Ct));
        await Assert.ThrowsAsync<ArgumentOutOfRangeException>(() => _client.JoinCommunitySubgroupAsync(Team, "555@g.us", (SubgroupKind)99, Ct));

        _bridge.On("GET /v1/status-updates/audience", """{"who":"except","people":12,"known":true}""")
            .On("POST /v1/connect", """{"isPaired":true}""")
            .On("GET /v1/settings/link-previews", """{"disabled":true}""")
            .On("POST /v1/users/username", """{"status":"found","jid":"77@lid","phoneNumber":"15550100@s.whatsapp.net","username":"alice","isBusiness":false,"businessName":null}""")
            .On("POST /v1/communities/subgroups/join", """{"jid":"555@g.us","waitsApproval":false}""")
            .On("GET /v1/newsletters/capabilities?jid=123%40newsletter", """["EDIT","SEND"]""")
            .On("GET /v1/newsletters/capabilities/all", """{"123@newsletter":["EDIT"]}""");
        Assert.Equal(new StatusAudience("except", 12, true), await _client.GetStatusAudienceAsync(Ct));
        Assert.True((await _client.ConnectAsync(Ct)).IsPaired);
        Assert.True(await _client.GetLinkPreviewsDisabledAsync(Ct));
        Assert.Equal(new UsernameLookupResult(UsernameLookupStatus.Found, Private, Ana, "alice", false, null), await _client.FindByUsernameAsync("alice", "1234", Ct));
        foreach (var kind in Enum.GetValues<SubgroupKind>())
        {
            Assert.Equal(new JoinedGroup("555@g.us", false), await _client.JoinCommunitySubgroupAsync(Team, "555@g.us", kind, Ct));
            Assert.Equal(kind.ToString().ToLowerInvariant(), _bridge.Json().GetProperty("kind").GetString());
        }

        Assert.Equal(["EDIT", "SEND"], await _client.GetNewsletterAdminCapabilitiesAsync("123@newsletter", Ct));
        Assert.Equal(["EDIT"], (await _client.ListNewsletterAdminCapabilitiesAsync(Ct))["123@newsletter"]);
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

    private sealed class PollVotesComparer : IEqualityComparer<PollOptionVotes>
    {
        public bool Equals(PollOptionVotes? x, PollOptionVotes? y) =>
            x is not null && y is not null && x.Name == y.Name && x.Voters.SequenceEqual(y.Voters);

        public int GetHashCode(PollOptionVotes value) => 0;
    }
}
