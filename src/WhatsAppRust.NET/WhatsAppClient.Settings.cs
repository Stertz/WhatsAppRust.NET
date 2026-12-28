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

    /// <summary>Removes app-state actions from a collection across linked devices.</summary>
    public Task RemoveAppStateAsync(string collection, IReadOnlyList<AppStateChange> changes, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(collection);
        ArgumentNullException.ThrowIfNull(changes);
        return DoAsync(HttpMethod.Post, "v1/app-state/remove", Json(new(collection, changes), WireJson.Default.AppStateRequest), cancellationToken);
    }

    /// <summary>Reads again a collection of settings; what changed comes as events.</summary>
    /// <param name="fromStart">Reads all of it, not only what is new.</param>
    public Task FetchAppStateAsync(string collection, bool fromStart = false, CancellationToken cancellationToken = default) =>
        DoAsync(HttpMethod.Post, "v1/app-state/fetch", Json(new(collection, fromStart), WireJson.Default.CollectionRequest), cancellationToken);

    /// <summary>Asks the phone for a whole collection of settings, when reading it keeps failing.</summary>
    public Task RecoverAppStateAsync(string collection, CancellationToken cancellationToken = default) =>
        DoAsync(HttpMethod.Post, "v1/app-state/recover", Json(new(collection, false), WireJson.Default.CollectionRequest), cancellationToken);

    /// <summary>Whether link previews are disabled on the account, as synced so far; null when unknown.</summary>
    public async Task<bool?> GetLinkPreviewsDisabledAsync(CancellationToken cancellationToken = default) =>
        (await ReadAsync(HttpMethod.Get, "v1/settings/link-previews", null, WireJson.Default.LinkPreviewsState, cancellationToken).ConfigureAwait(false)).Disabled;

    /// <summary>Enables or disables automatic link previews across linked devices.</summary>
    public Task SetLinkPreviewsDisabledAsync(bool disabled, CancellationToken cancellationToken = default) =>
        DoAsync(HttpMethod.Put, "v1/settings/link-previews", Json(new(disabled), WireJson.Default.LinkPreviewsRequest), cancellationToken);

    /// <summary>Sets whether archived chats stay archived when new messages arrive.</summary>
    public Task SetKeepChatsArchivedAsync(bool keep, CancellationToken cancellationToken = default) =>
        DoAsync(HttpMethod.Put, "v1/settings/keep-archived", Json(new(keep), WireJson.Default.KeepArchivedRequest), cancellationToken);

    /// <summary>Replaces the account's favorite chats in display order; an empty list clears them.</summary>
    public Task SetFavoritesAsync(IReadOnlyList<string> chats, CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(chats);
        return DoAsync(HttpMethod.Put, "v1/favorites", Json(new(chats), WireJson.Default.FavoritesRequest), cancellationToken);
    }

    /// <summary>Clears the messages of a chat across linked devices.</summary>
    public Task ClearChatAsync(string chat, bool deleteStarred = false, bool deleteMedia = false, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(chat);
        return DoAsync(HttpMethod.Post, "v1/chats/clear", Json(new(chat, deleteStarred, deleteMedia), WireJson.Default.ClearChatRequest), cancellationToken);
    }

    /// <summary>Deletes a chat across linked devices.</summary>
    public Task DeleteChatAsync(string chat, bool deleteMedia = true, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(chat);
        return DoAsync(HttpMethod.Post, "v1/chats/delete", Json(new(chat, deleteMedia), WireJson.Default.DeleteChatRequest), cancellationToken);
    }

    /// <summary>Moves a chat into or out of the locked chats folder across linked devices.</summary>
    public Task SetChatLockedAsync(string chat, bool locked, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(chat);
        return DoAsync(HttpMethod.Put, "v1/chats/lock", Json(new(chat, locked), WireJson.Default.LockChatRequest), cancellationToken);
    }

    /// <summary>Mutes or unmutes status updates from a contact across linked devices.</summary>
    public Task SetStatusMutedAsync(string jid, bool muted, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(jid);
        return DoAsync(HttpMethod.Put, "v1/status-updates/mute", Json(new(jid, muted), WireJson.Default.MuteStatusRequest), cancellationToken);
    }
}
