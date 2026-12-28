using Google.Protobuf;

using WhatsAppRust.NET.Protocol;

namespace WhatsAppRust.NET;

public sealed partial class WhatsAppClient
{
    /// <summary>Lists all newsletter channels this account follows.</summary>
    public Task<NewsletterMetadata[]> ListSubscribedNewslettersAsync(CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Get, "v1/newsletters", null, WireJson.Default.NewsletterMetadataArray, cancellationToken);

    /// <summary>Creates a new newsletter channel.</summary>
    public Task<NewsletterMetadata> CreateNewsletterAsync(string name, string? description = null, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(name);
        return ReadAsync(HttpMethod.Post, "v1/newsletters",
            Json(new(name, description), WireJson.Default.CreateNewsletterRequest), WireJson.Default.NewsletterMetadata, cancellationToken);
    }

    /// <summary>Updates a newsletter's name and/or description.</summary>
    public Task<NewsletterMetadata> UpdateNewsletterAsync(string newsletter, string? name = null, string? description = null, CancellationToken cancellationToken = default)
    {
        if (name is null && description is null)
        {
            throw new ArgumentException("Provide a name or description to update.", nameof(name));
        }

        return ReadAsync(HttpMethod.Put, At("v1/newsletters", newsletter),
            Json(new(name, description), WireJson.Default.UpdateNewsletterRequest), WireJson.Default.NewsletterMetadata, cancellationToken);
    }

    /// <summary>Permanently deletes a newsletter channel owned by this account.</summary>
    public Task DeleteNewsletterAsync(string newsletter, CancellationToken cancellationToken = default) =>
        DoAsync(HttpMethod.Delete, At("v1/newsletters", newsletter), null, cancellationToken);

    /// <summary>Fetches metadata for a newsletter channel by JID.</summary>
    public Task<NewsletterMetadata> GetNewsletterMetadataAsync(string newsletter, CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Get, At("v1/newsletters/info", newsletter), null, WireJson.Default.NewsletterMetadata, cancellationToken);

    /// <summary>Fetches metadata for a newsletter channel by its invite code.</summary>
    public Task<NewsletterMetadata> GetNewsletterMetadataByInviteAsync(string inviteCode, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(inviteCode);
        return ReadAsync(HttpMethod.Get, $"v1/newsletters/invite?code={Uri.EscapeDataString(inviteCode)}", null,
            WireJson.Default.NewsletterMetadata, cancellationToken);
    }

    /// <summary>Subscribes to a newsletter channel.</summary>
    public Task<NewsletterMetadata> JoinNewsletterAsync(string newsletter, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(newsletter);
        return ReadAsync(HttpMethod.Post, "v1/newsletters/join", Json(new(newsletter), WireJson.Default.JidRequest),
            WireJson.Default.NewsletterMetadata, cancellationToken);
    }

    /// <summary>Unsubscribes from a newsletter channel.</summary>
    public Task LeaveNewsletterAsync(string newsletter, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(newsletter);
        return DoAsync(HttpMethod.Post, "v1/newsletters/leave", Json(new(newsletter), WireJson.Default.JidRequest), cancellationToken);
    }

    /// <summary>Sets the profile picture (JPEG) of a newsletter channel.</summary>
    public Task<NewsletterMetadata> SetNewsletterPictureAsync(string newsletter, byte[] jpeg, CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Put, At("v1/newsletters/photo", newsletter), Binary(jpeg), WireJson.Default.NewsletterMetadata, cancellationToken);

    /// <summary>Removes the profile picture of a newsletter channel.</summary>
    public Task<NewsletterMetadata> RemoveNewsletterPictureAsync(string newsletter, CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Delete, At("v1/newsletters/photo", newsletter), null, WireJson.Default.NewsletterMetadata, cancellationToken);

    /// <summary>Fetches messages posted in a newsletter channel.</summary>
    public Task<NewsletterMessage[]> GetNewsletterMessagesAsync(string newsletter, uint count = 20, ulong? beforeServerId = null, CancellationToken cancellationToken = default)
    {
        ArgumentOutOfRangeException.ThrowIfZero(count);
        var path = $"{At("v1/newsletters/messages", newsletter)}&count={count}";
        if (beforeServerId is { } before)
        {
            path += $"&before={before}";
        }

        return ReadAsync(HttpMethod.Get, path, null, WireJson.Default.NewsletterMessageArray, cancellationToken);
    }

    /// <summary>Lists followers of a newsletter channel (admin only).</summary>
    public Task<NewsletterFollower[]> GetNewsletterFollowersAsync(string newsletter, uint count = 20, CancellationToken cancellationToken = default)
    {
        ArgumentOutOfRangeException.ThrowIfZero(count);
        return ReadAsync(HttpMethod.Get, $"{At("v1/newsletters/followers", newsletter)}&count={count}", null,
            WireJson.Default.NewsletterFollowerArray, cancellationToken);
    }

    /// <summary>Fetches admin metadata and profile settings for a newsletter channel.</summary>
    public Task<NewsletterAdminInfo> GetNewsletterAdminInfoAsync(string newsletter, CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Get, At("v1/newsletters/admin", newsletter), null, WireJson.Default.NewsletterAdminInfo, cancellationToken);

    /// <summary>Fetches this account's own reactions and poll votes in a newsletter channel.</summary>
    public Task<NewsletterMyAddOn[]> GetNewsletterMyAddOnsAsync(string newsletter, uint limit = 20, CancellationToken cancellationToken = default)
    {
        ArgumentOutOfRangeException.ThrowIfZero(limit);
        return ReadAsync(HttpMethod.Get, $"{At("v1/newsletters/addons", newsletter)}&limit={limit}", null,
            WireJson.Default.NewsletterMyAddOnArray, cancellationToken);
    }

    /// <summary>Returns the admin capabilities of this account for a newsletter channel.</summary>
    public Task<string[]> GetNewsletterAdminCapabilitiesAsync(string newsletter, CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Get, At("v1/newsletters/capabilities", newsletter), null, WireJson.Default.StringArray, cancellationToken);

    /// <summary>Returns the admin capabilities of this account for every newsletter channel it administers.</summary>
    public Task<Dictionary<string, string[]>> ListNewsletterAdminCapabilitiesAsync(CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Get, "v1/newsletters/capabilities/all", null, WireJson.Default.DictionaryStringStringArray, cancellationToken);

    /// <summary>Transfers ownership of a newsletter channel to another admin.</summary>
    public Task ChangeNewsletterOwnerAsync(string newsletter, string userJid, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(newsletter);
        ArgumentException.ThrowIfNullOrWhiteSpace(userJid);
        return DoAsync(HttpMethod.Post, "v1/newsletters/owner",
            Json(new(newsletter, userJid), WireJson.Default.NewsletterUserRequest), cancellationToken);
    }

    /// <summary>Demotes an admin of a newsletter channel.</summary>
    public Task DemoteNewsletterAdminAsync(string newsletter, string userJid, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(newsletter);
        ArgumentException.ThrowIfNullOrWhiteSpace(userJid);
        return DoAsync(HttpMethod.Post, "v1/newsletters/demote",
            Json(new(newsletter, userJid), WireJson.Default.NewsletterUserRequest), cancellationToken);
    }

    /// <summary>Mutes or unmutes admin notifications for a newsletter channel.</summary>
    public Task SetNewsletterAdminMuteAsync(string newsletter, bool muted, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(newsletter);
        return DoAsync(HttpMethod.Put, "v1/newsletters/mute/admin",
            Json(new(newsletter, muted), WireJson.Default.MuteStatusRequest), cancellationToken);
    }

    /// <summary>Mutes or unmutes follower activity notifications for a newsletter channel.</summary>
    public Task SetNewsletterFollowerMuteAsync(string newsletter, bool muted, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(newsletter);
        return DoAsync(HttpMethod.Put, "v1/newsletters/mute/follower",
            Json(new(newsletter, muted), WireJson.Default.MuteStatusRequest), cancellationToken);
    }

    /// <summary>Subscribes to live reaction/view updates for a newsletter channel and returns the subscription duration.</summary>
    public async Task<TimeSpan> SubscribeNewsletterLiveUpdatesAsync(string newsletter, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(newsletter);
        var res = await ReadAsync(HttpMethod.Post, "v1/newsletters/live", Json(new(newsletter), WireJson.Default.JidRequest),
            WireJson.Default.NewsletterLiveSubscription, cancellationToken).ConfigureAwait(false);
        return TimeSpan.FromSeconds(res.DurationSeconds);
    }

    /// <summary>Sends a poll to a newsletter channel and returns the sent message ID.</summary>
    public async Task<string> SendNewsletterPollAsync(string newsletter, string question, IReadOnlyList<string> options, uint selectableCount = 1, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(newsletter);
        ArgumentException.ThrowIfNullOrWhiteSpace(question);
        ArgumentNullException.ThrowIfNull(options);
        var res = await ReadAsync(HttpMethod.Post, "v1/newsletters/polls",
            Json(new(newsletter, question, options, selectableCount), WireJson.Default.NewsletterPollRequest),
            WireJson.Default.MessageIdResult, cancellationToken).ConfigureAwait(false);
        return res.Id;
    }

    /// <summary>Votes on a newsletter channel poll and returns the stanza ID.</summary>
    public Task<string> SendNewsletterPollVoteAsync(string newsletter, ulong serverId, IReadOnlyList<string> options, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(newsletter);
        ArgumentOutOfRangeException.ThrowIfZero(serverId);
        ArgumentNullException.ThrowIfNull(options);
        return ReadAsync(HttpMethod.Post, "v1/newsletters/polls/vote",
            Json(new(newsletter, serverId, options), WireJson.Default.NewsletterPollVoteRequest), WireJson.Default.String, cancellationToken);
    }

    /// <summary>Reacts to a newsletter message (pass empty string to remove the reaction) and returns the stanza ID.</summary>
    public Task<string> SendNewsletterReactionAsync(string newsletter, ulong serverId, string reaction, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(newsletter);
        ArgumentOutOfRangeException.ThrowIfZero(serverId);
        ArgumentNullException.ThrowIfNull(reaction);
        return ReadAsync(HttpMethod.Post, "v1/newsletters/reactions",
            Json(new(newsletter, serverId, reaction), WireJson.Default.NewsletterReactionRequest), WireJson.Default.String, cancellationToken);
    }

    /// <summary>Edits a previously posted newsletter message.</summary>
    public Task EditNewsletterMessageAsync(string newsletter, string messageId, Message newContent, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(newsletter);
        ArgumentException.ThrowIfNullOrWhiteSpace(messageId);
        ArgumentNullException.ThrowIfNull(newContent);
        return DoAsync(HttpMethod.Put, "v1/newsletters/messages",
            Json(new(newsletter, messageId, newContent.ToByteArray()), WireJson.Default.EditNewsletterMessageRequest), cancellationToken);
    }

    /// <summary>Revokes (deletes) a previously posted newsletter message.</summary>
    public Task RevokeNewsletterMessageAsync(string newsletter, string messageId, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(messageId);
        return DoAsync(HttpMethod.Delete, $"{At("v1/newsletters/messages", newsletter)}&messageId={Uri.EscapeDataString(messageId)}", null, cancellationToken);
    }
}
