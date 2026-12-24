// Links a number the first time, then answers "pong" to whoever writes "ping".
// dotnet run --project samples/Quickstart -- <path of whatsapp-bridge>
using WhatsAppRust.NET;

await using var bridge = await WhatsAppBridge.StartAsync(new()
{
    StateDirectory = ".local/session",
    // Only to run from the source: the package brings its own.
    ExecutablePath = args.FirstOrDefault()
});
var whatsapp = bridge.Client;

if ((await whatsapp.GetStatusAsync()).IsPaired)
{
    await whatsapp.ConnectAsync();
}
else
{
    await foreach (var update in whatsapp.PairAsync())
    {
        Console.WriteLine(update.State == PairingState.Code ? $"Show this as a QR code and scan it: {update.Code}" : $"Pairing: {update.State}");
    }
}

using var stop = new CancellationTokenSource();
Console.CancelKeyPress += (_, pressed) =>
{
    pressed.Cancel = true;
    stop.Cancel();
};

try
{
    await whatsapp.ListenAsync(async (received, cancellationToken) =>
    {
        if (received.GetMessage() is { Info.IsFromMe: false, Text: "ping" } message)
        {
            await whatsapp.SendTextAsync(message.Chat, "pong", replyTo: message, cancellationToken);
        }
    }, (received, error) => Console.Error.WriteLine($"{received.Type}: {error.Message}"), stop.Token);
}
catch (OperationCanceledException)
{
    Console.WriteLine("Bye.");
}
