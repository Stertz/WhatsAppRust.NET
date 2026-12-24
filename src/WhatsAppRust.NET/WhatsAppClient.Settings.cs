namespace WhatsAppRust.NET;

public sealed partial class WhatsAppClient
{
    /// <summary>
    /// Changes settings the account shares among its devices, such as a pinned, archived, muted or starred chat. Settings
    /// that WhatsApp does not know are refused, as a wrong one would break them on every device.
    /// </summary>
    /// <param name="collection">Where WhatsApp keeps the setting, such as <c>regular_low</c>.</param>
    public Task SendAppStateAsync(string collection, IReadOnlyList<AppStateChange> changes, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(collection);
        ArgumentNullException.ThrowIfNull(changes);
        return DoAsync(HttpMethod.Post, "v1/app-state/send", Json(new(collection, changes), WireJson.Default.AppStateRequest), cancellationToken);
    }

    /// <summary>Reads again a collection of settings; what changed comes as events.</summary>
    /// <param name="fromStart">Reads all of it, not only what is new.</param>
    public Task FetchAppStateAsync(string collection, bool fromStart = false, CancellationToken cancellationToken = default) =>
        DoAsync(HttpMethod.Post, "v1/app-state/fetch", Json(new(collection, fromStart), WireJson.Default.CollectionRequest), cancellationToken);

    /// <summary>Asks the phone for a whole collection of settings, when reading it keeps failing.</summary>
    public Task RecoverAppStateAsync(string collection, CancellationToken cancellationToken = default) =>
        DoAsync(HttpMethod.Post, "v1/app-state/recover", Json(new(collection, false), WireJson.Default.CollectionRequest), cancellationToken);
}
