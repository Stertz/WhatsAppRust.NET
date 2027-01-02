namespace WhatsAppRust.NET.Tests;

/// <summary>Starts the real bridge, without reaching WhatsApp. WHATSAPP_BRIDGE tells where it is; the CI always does.</summary>
public sealed class BridgeTests : IDisposable
{
    private static readonly string? Executable = Environment.GetEnvironmentVariable("WHATSAPP_BRIDGE");
    private readonly string _folder = Directory.CreateTempSubdirectory("whatsapp-bridge-").FullName;

    private static CancellationToken Ct => TestContext.Current.CancellationToken;

    public void Dispose() => Directory.Delete(_folder, true);

    private async Task<WhatsAppBridge> StartAsync(Action<string>? log = null)
    {
        Assert.SkipWhen(Executable is null, "Set WHATSAPP_BRIDGE to the bridge to test with it.");
        return await WhatsAppBridge.StartAsync(new() { StateDirectory = _folder, ExecutablePath = Executable, DeviceName = "Tests", Log = log }, Ct);
    }

    [Fact]
    public async Task ANewSessionIsNotLinkedAndRefusesWhatNeedsWhatsApp()
    {
        List<string> log = [];
        await using var bridge = await StartAsync(log.Add);
        Assert.Equal(new ConnectionStatus(false, false, false), await bridge.Client.GetStatusAsync(Ct));
        Assert.Contains(log, x => x.Contains("listening on http://127.0.0.1:", StringComparison.Ordinal));
        Assert.Empty(await bridge.Client.GetContactsAsync(Ct));
        Assert.NotEmpty(await bridge.Client.GenerateMessageIdAsync(Ct));
        const string ana = "15550100@s.whatsapp.net";
        Func<Task>[] operations =
        [
            () => bridge.Client.ChangeGroupAsync("444@g.us", new() { Description = "", AdminsApprove = true }, Ct), () => bridge.Client.JoinGroupAsync("AbC", Ct),
            () => bridge.Client.JoinGroupAsync("https://web.whatsapp.com/accept?code=AbC", Ct), () => bridge.Client.GetInvitedGroupAsync("whatsapp://chat/?code=AbC", Ct),
            () => bridge.Client.ForwardAsync(ana, new() { Conversation = "hi" }, Ct), () => bridge.Client.GetCatalogAsync(ana, cancellationToken: Ct),
            () => bridge.Client.SaveQuickReplyAsync("1", "hi", "Hello", cancellationToken: Ct), () => bridge.Client.SetLabelAsync("4", ana, true, cancellationToken: Ct),
            () => bridge.Client.ScheduleAsync(ana, "hi", DateTimeOffset.UtcNow.AddHours(1), Ct), () => bridge.Client.GetRestrictionAsync(Ct),
            () => bridge.Client.GetNewChatLimitAsync(Ct), () => bridge.Client.SetThemePictureAsync(ana, [1], cancellationToken: Ct),
            () => bridge.Client.ConnectAsync(Ct), () => bridge.Client.LogoutAsync(Ct), () => bridge.Client.SendTextAsync(ana, "hi", cancellationToken: Ct),
            () => bridge.Client.UploadAsync([1], MediaKind.Document, Ct), () => bridge.Client.GetGroupsAsync(Ct), () => bridge.Client.GetPictureAsync(ana, cancellationToken: Ct),
            () => bridge.Client.MarkReadAsync(ana, ["M1"], cancellationToken: Ct), () => bridge.Client.SetTypingAsync(ana, TypingState.Recording, Ct),
            () => bridge.Client.DownloadAsync(new Protocol.Message.Types.ImageMessage(), Ct), () => bridge.Client.GetPrivacyAsync(Ct),
            () => bridge.Client.VotePollAsync(new("444@g.us", "P1", true), new byte[32], ["Yes"], Ct),
            () => bridge.Client.RequestHistoryAsync(new(ana, "M1", false), DateTimeOffset.UnixEpoch, cancellationToken: Ct),
            () => bridge.Client.SendAppStateAsync("regular_low", [new(["pin_v1", ana], 5, [8, 1])], Ct), () => bridge.Client.PlaceCallAsync(ana, cancellationToken: Ct)
        ];
        foreach (var operation in operations)
        {
            Assert.True((await Assert.ThrowsAsync<WhatsAppException>(operation)).IsDisconnected);
        }

        var invalidLink = await Assert.ThrowsAsync<WhatsAppException>(() => bridge.Client.JoinGroupAsync("https://example.com/AbC", Ct));
        Assert.Equal(System.Net.HttpStatusCode.BadRequest, invalidLink.StatusCode);
    }

    [Fact]
    public async Task AVoteIsOpenedByTheBridgeWithoutAConnection()
    {
        await using var bridge = await StartAsync();
        var messages = File.ReadLines(Path.Combine(AppContext.BaseDirectory, "events.ndjson")).Select(line =>
        {
            using var parsed = System.Text.Json.JsonDocument.Parse(line);
            return new WhatsAppEvent(parsed.RootElement.GetProperty("type").GetString()!, parsed.RootElement.GetProperty("data").Clone()).GetMessage();
        }).OfType<IncomingMessage>().ToArray();
        var poll = messages.Select(x => x.GetPoll()).OfType<Poll>().Single();
        var vote = messages.Single(x => x.Content.PollUpdateMessage is not null);
        // The poll the vote is for has the same options and secret, and is of the account.
        poll = poll with { Reference = new("444@g.us", "P1", false, "88@lid") };
        Assert.Equal(["Massa"], await bridge.Client.OpenVoteAsync(poll, vote, Ct));
        var wrong = poll with { Secret = new byte[32] };
        Assert.Equal(System.Net.HttpStatusCode.BadRequest, (await Assert.ThrowsAsync<WhatsAppException>(() => bridge.Client.OpenVoteAsync(wrong, vote, Ct))).StatusCode);
    }

    [Fact]
    public async Task TwoBridgesDoNotShareASessionAndTheFolderIsFreeAfterwards()
    {
        var first = await StartAsync();
        await Assert.ThrowsAsync<IOException>(() => StartAsync());
        await first.DisposeAsync();
        await first.DisposeAsync();
        Assert.True(first.Completion.IsCompleted);
        await using var second = await StartAsync();
        Assert.False(second.Completion.IsCompleted);
    }

    [Fact]
    public async Task ANewListenerTakesThePlaceOfTheOther()
    {
        await using var bridge = await StartAsync();
        using var stop = CancellationTokenSource.CreateLinkedTokenSource(Ct);
        // Whichever the bridge hears first is the one replaced.
        Task[] listeners = [Listen(), Listen()];
        var replaced = await Task.WhenAny(listeners).WaitAsync(TimeSpan.FromSeconds(20), Ct);
        await Assert.ThrowsAsync<EndOfStreamException>(() => replaced);
        await stop.CancelAsync();
        await Assert.ThrowsAnyAsync<OperationCanceledException>(() => listeners.Single(x => x != replaced));
        Task Listen() => bridge.Client.ListenAsync((_, _) => Task.CompletedTask, cancellationToken: stop.Token);
    }

    [Fact]
    public async Task ABridgeThatDoesNotStartSaysWhy()
    {
        using var output = new StringReader("Error: \"the folder is broken\"");
        var error = await Assert.ThrowsAsync<InvalidOperationException>(() => WhatsAppBridge.ReadEndpointAsync(output, null, Ct));
        Assert.Contains("the folder is broken", error.Message, StringComparison.Ordinal);
    }

    [Fact]
    public void TheBridgeIsFoundBesideTheApplicationOrInTheFolderOfThePlatform()
    {
        Assert.Throws<PlatformNotSupportedException>(() => WhatsAppBridge.FindExecutable(_folder));
        var name = OperatingSystem.IsWindows() ? "whatsapp-bridge.exe" : "whatsapp-bridge";
        var system = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
        var native = Path.Combine(_folder, "runtimes", $"{system}-{System.Runtime.InteropServices.RuntimeInformation.ProcessArchitecture.ToString().ToLowerInvariant()}", "native");
        Directory.CreateDirectory(native);
        File.WriteAllText(Path.Combine(native, name), "");
        Assert.Equal(Path.Combine(native, name), WhatsAppBridge.FindExecutable(_folder));
        if (!OperatingSystem.IsWindows())
        {
            Assert.True(File.GetUnixFileMode(Path.Combine(native, name)).HasFlag(UnixFileMode.UserExecute));
        }

        File.WriteAllText(Path.Combine(_folder, name), "");
        Assert.Equal(Path.Combine(_folder, name), WhatsAppBridge.FindExecutable(_folder));
    }

    [Fact]
    public async Task HealthAndMemoryDiagnosticsWorkOnLiveBridge()
    {
        var bridge = await StartAsync();
        try
        {
            Assert.True(bridge.ProcessId > 0);
            Assert.True(bridge.IsRunning);

            var process = bridge.GetProcessMetrics();
            Assert.Equal(bridge.ProcessId, process.ProcessId);
            Assert.True(process.WorkingSetBytes > 0);
            Assert.True(process.ThreadCount > 0);

            var memory = await bridge.Client.GetMemoryReportAsync(Ct);
            Assert.Contains("=== Memory Report ===", memory.Summary, StringComparison.Ordinal);
            Assert.Contains("presence_subscriptions", memory.Collections.Keys);
            Assert.Contains("signal_sessions", memory.Collections.Keys);
            Assert.Contains("inbound_chat_charged_bytes", memory.ByteCounters.Keys);
            Assert.Contains("session_locks", memory.Counts.Keys);
            Assert.NotEmpty(memory.GetMemoryBreakdown(includeZero: true));

            var resources = await bridge.Client.GetResourceReportAsync(Ct);
            Assert.Contains("=== Resource Report ===", resources.Summary, StringComparison.Ordinal);
            Assert.Contains("group_cache", resources.Client.Collections.Keys);

            var snapshot = await bridge.GetHealthSnapshotAsync(Ct);
            Assert.Equal(bridge.ProcessId, snapshot.Process.ProcessId);
            Assert.False(snapshot.Session.IsPaired);
            Assert.False(snapshot.Session.IsConnected);
            Assert.False(snapshot.Session.IsLoggedIn);
            Assert.False(snapshot.Session.IsReady);
            Assert.Contains("presence_subscriptions", snapshot.Session.Resources.Client.Collections.Keys);
        }
        finally
        {
            await bridge.DisposeAsync();
        }

        Assert.False(bridge.IsRunning);
        Assert.Throws<ObjectDisposedException>(() => bridge.GetProcessMetrics());
        await Assert.ThrowsAsync<ObjectDisposedException>(() => bridge.GetHealthSnapshotAsync(Ct));
    }
}
