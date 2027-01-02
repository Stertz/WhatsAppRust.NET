using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Security.Cryptography;

namespace WhatsAppRust.NET;

/// <summary>How a session runs.</summary>
public sealed record WhatsAppBridgeOptions
{
    /// <summary>The folder that keeps the session of one number. Whoever reads it can use the account: keep it private.</summary>
    public required string StateDirectory { get; init; }

    /// <summary>The name the phone shows among the linked devices. It is told once, when the number is linked.</summary>
    public string DeviceName { get; init; } = "WhatsAppRust.NET";

    /// <summary>The bridge to run. Without it, the one that comes in the package.</summary>
    public string? ExecutablePath { get; init; }

    /// <summary>Receives the log of the bridge, line by line.</summary>
    public Action<string>? Log { get; init; }
}

/// <summary>
/// The session of one WhatsApp number: the bridge process that keeps it connected and the <see cref="Client"/> to use it.
/// The process ends with this object, or with the application if it stops abruptly.
/// </summary>
public sealed class WhatsAppBridge : IAsyncDisposable
{
    private const string Listening = "listening on ";
    private static readonly TimeSpan StartsWithin = TimeSpan.FromSeconds(30), EndsWithin = TimeSpan.FromSeconds(10);

    private readonly Process _process;
    private readonly FileStream _lease;
    private readonly Task _log;
    private readonly DateTimeOffset _startedAt;
    private int _disposed;

    private WhatsAppBridge(Process process, FileStream lease, WhatsAppClient client, Task log)
    {
        (_process, _lease, Client, _log) = (process, lease, client, log);
        ProcessId = process.Id;
        _startedAt = DateTimeOffset.UtcNow;
        Completion = process.WaitForExitAsync(CancellationToken.None);
    }

    public WhatsAppClient Client { get; }

    /// <summary>The OS process identifier of the <c>whatsapp-bridge</c> process hosting this line.</summary>
    public int ProcessId { get; }

    /// <summary>Whether the bridge process is still running and has not been disposed.</summary>
    public bool IsRunning => Volatile.Read(ref _disposed) == 0 && !Completion.IsCompleted;

    /// <summary>Ends when the bridge process does. Start another one to go on, such as after another copy of the session replaced this one.</summary>
    public Task Completion { get; }

    /// <summary>Reads current OS-level memory, CPU and thread metrics for this line's bridge process.</summary>
    public BridgeProcessMetrics GetProcessMetrics()
    {
        ObjectDisposedException.ThrowIf(Volatile.Read(ref _disposed) != 0, this);
        _process.Refresh();
        if (_process.HasExited)
        {
            throw new InvalidOperationException("The WhatsApp bridge process has exited.");
        }

        return ReadProcessMetrics(_process, ProcessId, _startedAt);
    }

    /// <summary>Collects both OS-level process metrics and the WhatsApp session health/resource report in one call.</summary>
    public async Task<BridgeHealthSnapshot> GetHealthSnapshotAsync(CancellationToken cancellationToken = default)
    {
        ObjectDisposedException.ThrowIf(Volatile.Read(ref _disposed) != 0, this);
        var session = await Client.GetHealthAsync(cancellationToken).ConfigureAwait(false);
        return new(GetProcessMetrics(), session);
    }

    internal static BridgeProcessMetrics ReadProcessMetrics(Process process, int processId, DateTimeOffset startedAt) =>
        new(
            processId,
            process.WorkingSet64,
            process.PrivateMemorySize64,
            process.VirtualMemorySize64,
            process.TotalProcessorTime,
            process.Threads.Count,
            startedAt);

    /// <summary>Starts the session kept in the folder, or an empty one to link.</summary>
    /// <exception cref="IOException">Another bridge already uses the folder.</exception>
    public static async Task<WhatsAppBridge> StartAsync(WhatsAppBridgeOptions options, CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(options);
        ArgumentException.ThrowIfNullOrWhiteSpace(options.StateDirectory);
        ArgumentException.ThrowIfNullOrWhiteSpace(options.DeviceName);
        var executable = options.ExecutablePath ?? FindExecutable(AppContext.BaseDirectory);
        var directory = Directory.CreateDirectory(options.StateDirectory).FullName;
        var lease = new FileStream(Path.Combine(directory, "session.lock"), FileMode.OpenOrCreate, FileAccess.ReadWrite, FileShare.None);
        var token = Convert.ToHexString(RandomNumberGenerator.GetBytes(32));
        var start = new ProcessStartInfo(executable)
        {
            UseShellExecute = false,
            CreateNoWindow = true,
            // The bridge ends when this closes, so it does not outlive the application.
            RedirectStandardInput = true,
            RedirectStandardError = true,
            ArgumentList = { "-port", "0", "-state-dir", directory, "-device-name", options.DeviceName }
        };
        start.Environment["WHATSAPP_BRIDGE_TOKEN"] = token;
        var process = new Process { StartInfo = start };
        var started = false;
        try
        {
            started = process.Start();
            using var timeout = CancellationTokenSource.CreateLinkedTokenSource(cancellationToken);
            timeout.CancelAfter(StartsWithin);
            var endpoint = await ReadEndpointAsync(process.StandardError, options.Log, timeout.Token).ConfigureAwait(false);
            // Read for as long as the bridge runs: a full pipe would block it.
            var log = CopyLogAsync(process.StandardError, options.Log);
            return new WhatsAppBridge(process, lease, new WhatsAppClient(endpoint, token), log);
        }
        catch
        {
            if (started && !process.HasExited)
            {
                process.Kill();
            }

            process.Dispose();
            await lease.DisposeAsync().ConfigureAwait(false);
            throw;
        }
    }

    /// <summary>Ends the session in order. The number stays linked, for the next start.</summary>
    public async ValueTask DisposeAsync()
    {
        if (Interlocked.Exchange(ref _disposed, 1) != 0)
        {
            return;
        }

        Client.Dispose();
        try
        {
            // Lets the bridge write what it holds in memory before it ends.
            _process.StandardInput.Close();
            await Completion.WaitAsync(EndsWithin).ConfigureAwait(false);
        }
        catch (Exception error) when (error is TimeoutException or IOException)
        {
            _process.Kill();
            await Completion.ConfigureAwait(false);
        }

        await _log.ConfigureAwait(false);
        _process.Dispose();
        await _lease.DisposeAsync().ConfigureAwait(false);
    }

    /// <summary>Beside the application when it is published for one platform, or in the folder of the platform.</summary>
    internal static string FindExecutable(string directory)
    {
        var name = OperatingSystem.IsWindows() ? "whatsapp-bridge.exe" : "whatsapp-bridge";
        var system = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
        var platform = $"{system}-{RuntimeInformation.ProcessArchitecture.ToString().ToLowerInvariant()}";
        string[] places = [Path.Combine(directory, name), Path.Combine(directory, "runtimes", platform, "native", name)];
        var found = places.FirstOrDefault(File.Exists)
            ?? throw new PlatformNotSupportedException($"The package has no WhatsApp bridge for {platform}. Build it and set {nameof(WhatsAppBridgeOptions.ExecutablePath)}.");
        if (!OperatingSystem.IsWindows())
        {
            var mode = File.GetUnixFileMode(found);
            // NuGet does not keep the permission to execute.
            if (!mode.HasFlag(UnixFileMode.UserExecute))
            {
                File.SetUnixFileMode(found, mode | UnixFileMode.UserExecute);
            }
        }

        return found;
    }

    internal static async Task<Uri> ReadEndpointAsync(TextReader output, Action<string>? log, CancellationToken cancellationToken)
    {
        var last = "It ended without saying why.";
        while (await output.ReadLineAsync(cancellationToken).ConfigureAwait(false) is { } line)
        {
            log?.Invoke(line);
            last = line;
            var at = line.IndexOf(Listening, StringComparison.Ordinal);
            if (at >= 0 && Uri.TryCreate(line[(at + Listening.Length)..], UriKind.Absolute, out var endpoint))
            {
                return endpoint;
            }
        }

        throw new InvalidOperationException($"The WhatsApp bridge did not start. {last}");
    }

    private static async Task CopyLogAsync(TextReader output, Action<string>? log)
    {
        while (await output.ReadLineAsync(CancellationToken.None).ConfigureAwait(false) is { } line)
        {
            log?.Invoke(line);
        }
    }
}
