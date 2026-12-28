# WhatsAppRust.NET

[![Release](https://github.com/Stertz/WhatsAppRust.NET/actions/workflows/release.yml/badge.svg?branch=main)](https://github.com/Stertz/WhatsAppRust.NET/actions/workflows/release.yml)
[![Upstream](https://github.com/Stertz/WhatsAppRust.NET/actions/workflows/upstream.yml/badge.svg?branch=main)](https://github.com/Stertz/WhatsAppRust.NET/actions/workflows/upstream.yml)
[![NuGet](https://img.shields.io/nuget/v/WhatsAppRust.NET?logo=nuget&label=NuGet)](https://www.nuget.org/packages/WhatsAppRust.NET)
[![GitHub Release](https://img.shields.io/github/v/release/Stertz/WhatsAppRust.NET?label=release&logo=github)](https://github.com/Stertz/WhatsAppRust.NET/releases)
[![Coverage](https://img.shields.io/badge/coverage-98.4%25-brightgreen?logo=dotnet)](https://github.com/Stertz/WhatsAppRust.NET/actions/workflows/release.yml)
[![whatsapp-rust API](https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2FStertz%2FWhatsAppRust.NET%2Fmain%2Fdocs%2Fcoverage.json)](https://github.com/Stertz/WhatsAppRust.NET/blob/main/docs/compatibility.md)
[![.NET 10 | 11](https://img.shields.io/badge/.NET-10.0%20%7C%2011.0-512BD4?logo=dotnet&logoColor=white)](https://dotnet.microsoft.com/)
[![Rust 1.95](https://img.shields.io/badge/Rust-1.95-DEA584?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Native AOT](https://img.shields.io/badge/Native_AOT-compatible-512BD4?logo=dotnet&logoColor=white)](https://learn.microsoft.com/dotnet/core/deploying/native-aot/)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue)](https://github.com/Stertz/WhatsAppRust.NET/blob/main/LICENSE)

WhatsApp for .NET, on top of the Rust library [whatsapp-rust](https://github.com/oxidezap/whatsapp-rust). Link a number as another device, then send and receive messages, files, groups, status updates and calls.

The library runs a small process, the bridge, for each number. It comes in the package for Windows, Linux (glibc 2.35 or later) and macOS, on x64 and Arm64. There is nothing else to install.

> This is not an official WhatsApp product. WhatsApp may block numbers that break its terms, such as by sending bulk messages.

## Start

Needs .NET 10 or later. Install `WhatsAppRust.NET` from [nuget.org](https://www.nuget.org/packages/WhatsAppRust.NET) or download the package from the [releases](https://github.com/Stertz/WhatsAppRust.NET/releases).

```csharp
using WhatsAppRust.NET;

await using var bridge = await WhatsAppBridge.StartAsync(new() { StateDirectory = "session" });
var whatsapp = bridge.Client;

if ((await whatsapp.GetStatusAsync()).IsPaired)
{
    await whatsapp.ConnectAsync();
}
else
{
    // Show each code as a QR code and scan it in the phone, under linked devices.
    await foreach (var update in whatsapp.PairAsync())
    {
        Console.WriteLine(update.Code ?? update.State.ToString());
    }
}

await whatsapp.WaitUntilReadyAsync(TimeSpan.FromMinutes(1));
await whatsapp.SendTextAsync(Jid.FromPhone("+1 555 0100"), "Hello from .NET");
```

Receive what happens in the session:

```csharp
await whatsapp.ListenAsync(async (received, cancellationToken) =>
{
    if (received.GetMessage() is { Info.IsFromMe: false } message)
    {
        await whatsapp.SendReactionAsync(message.Reference, "👍", cancellationToken);
    }
});
```

A message is confirmed to WhatsApp only after the handler finishes, so nothing is lost while the application is down. A handler that throws gets the event again.

## More

- [What of whatsapp-rust is available](https://github.com/Stertz/WhatsAppRust.NET/blob/main/docs/compatibility.md), and what is not yet
- [Events](https://github.com/Stertz/WhatsAppRust.NET/blob/main/docs/events.md) and [calls](https://github.com/Stertz/WhatsAppRust.NET/blob/main/docs/calls.md)
- [A complete example](https://github.com/Stertz/WhatsAppRust.NET/blob/main/samples/Quickstart/Program.cs)
- [Development, updates and releases](https://github.com/Stertz/WhatsAppRust.NET/blob/main/docs/development.md)

Any message WhatsApp has can be sent with `SendAsync` and the types of `WhatsAppRust.NET.Protocol`, even without a method of its own.

The session folder gives access to the account: protect it like a password. The bridge only listens on the machine itself and asks for a random token on every call.

## License

MIT. The bridge links code under other licenses, all permissive: see [NOTICE](https://github.com/Stertz/WhatsAppRust.NET/blob/main/bridge/NOTICE.md).
