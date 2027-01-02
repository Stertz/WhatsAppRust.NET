// Starts the bridge that came in the package and uses it without reaching WhatsApp.
using WhatsAppRust.NET;
using WhatsAppRust.NET.Protocol;

var folder = Directory.CreateTempSubdirectory("whatsapp-smoke-").FullName;
try
{
    await using var bridge = await WhatsAppBridge.StartAsync(new() { StateDirectory = folder });
    Expect(await bridge.Client.GetStatusAsync() == new ConnectionStatus(false, false, false), "a new session is not linked");
    Expect((await bridge.Client.GenerateMessageIdAsync()).Length > 0, "the bridge makes message ids");
    var health = await bridge.GetHealthSnapshotAsync();
    Expect(health.Process.ProcessId == bridge.ProcessId && health.Process.WorkingSetBytes > 0, "the bridge reports process metrics");
    Expect(!health.Session.IsReady && health.Session.Resources.Client.Collections.ContainsKey("presence_subscriptions"), "the bridge reports health and memory breakdown");
    try
    {
        await bridge.Client.SendAsync("15550100@s.whatsapp.net", new Message { Conversation = "hi" });
        Expect(false, "nothing is sent without a linked number");
    }
    catch (WhatsAppException error)
    {
        Expect(error.IsDisconnected, "the refusal says why");
    }
}
finally
{
    Directory.Delete(folder, true);
}

Console.WriteLine("The package works.");

static void Expect(bool condition, string what)
{
    if (!condition)
    {
        throw new InvalidOperationException($"Expected: {what}.");
    }
}
