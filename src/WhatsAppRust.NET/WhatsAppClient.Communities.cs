namespace WhatsAppRust.NET;

public sealed partial class WhatsAppClient
{
    /// <summary>Lists communities this account participates in.</summary>
    public Task<CommunityOverview[]> ListCommunitiesAsync(CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Get, "v1/communities", null, WireJson.Default.CommunityOverviewArray, cancellationToken);

    /// <summary>Fetches full metadata for every community this account participates in.</summary>
    public Task<Dictionary<string, Group>> GetCommunitiesMetadataAsync(CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Get, "v1/communities/metadata", null, WireJson.Default.DictionaryStringGroup, cancellationToken);

    /// <summary>Creates a new community.</summary>
    public Task<Group> CreateCommunityAsync(string name, string? description = null, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(name);
        return ReadAsync(HttpMethod.Post, "v1/communities",
            Json(new(name, description), WireJson.Default.CreateNewsletterRequest), WireJson.Default.Group, cancellationToken);
    }

    /// <summary>Deactivates a community owned by this account.</summary>
    public Task DeactivateCommunityAsync(string community, CancellationToken cancellationToken = default) =>
        DoAsync(HttpMethod.Delete, At("v1/communities", community), null, cancellationToken);

    /// <summary>Leaves a community.</summary>
    public Task LeaveCommunityAsync(string community, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(community);
        return DoAsync(HttpMethod.Post, "v1/communities/leave", Json(new(community), WireJson.Default.JidRequest), cancellationToken);
    }

    /// <summary>Allows or disallows subgroup suggestions from non-admin members of a community.</summary>
    public Task SetCommunitySubgroupSuggestionsAsync(string community, bool enabled, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(community);
        return DoAsync(HttpMethod.Put, "v1/communities/suggestions",
            Json(new(community, enabled), WireJson.Default.SubgroupSuggestionsRequest), cancellationToken);
    }

    /// <summary>Lists subgroups belonging to a community.</summary>
    public Task<CommunitySubgroup[]> GetCommunitySubgroupsAsync(string community, CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Get, At("v1/communities/subgroups", community), null, WireJson.Default.CommunitySubgroupArray, cancellationToken);

    /// <summary>Fetches participant counts for each subgroup in a community.</summary>
    public Task<Dictionary<string, uint>> GetCommunitySubgroupCountsAsync(string community, CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Get, At("v1/communities/subgroups/counts", community), null, WireJson.Default.DictionaryStringUInt32, cancellationToken);

    /// <summary>Queries metadata for a specific linked subgroup in a community.</summary>
    public Task<Group> QueryCommunitySubgroupAsync(string community, string subgroup, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(community);
        ArgumentException.ThrowIfNullOrWhiteSpace(subgroup);
        return ReadAsync(HttpMethod.Get,
            $"v1/communities/subgroups/info?communityJid={Uri.EscapeDataString(community)}&subgroupJid={Uri.EscapeDataString(subgroup)}",
            null, WireJson.Default.Group, cancellationToken);
    }

    /// <summary>Creates a new subgroup inside a community.</summary>
    public Task<Group> CreateCommunitySubgroupAsync(string community, string name, IReadOnlyList<string>? participants = null, bool hidden = false, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(community);
        ArgumentException.ThrowIfNullOrWhiteSpace(name);
        return ReadAsync(HttpMethod.Post, "v1/communities/subgroups",
            Json(new(community, name, participants ?? [], hidden), WireJson.Default.CreateSubgroupRequest),
            WireJson.Default.Group, cancellationToken);
    }

    /// <summary>Joins a subgroup of a community.</summary>
    public Task<JoinedGroup> JoinCommunitySubgroupAsync(string community, string subgroup, SubgroupKind kind = SubgroupKind.Regular, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(community);
        ArgumentException.ThrowIfNullOrWhiteSpace(subgroup);
        var kindName = kind switch
        {
            SubgroupKind.Regular => "regular",
            SubgroupKind.Announcement => "announcement",
            SubgroupKind.General => "general",
            _ => throw new ArgumentOutOfRangeException(nameof(kind))
        };
        return ReadAsync(HttpMethod.Post, "v1/communities/subgroups/join",
            Json(new(community, subgroup, kindName), WireJson.Default.JoinSubgroupRequest), WireJson.Default.JoinedGroup, cancellationToken);
    }

    /// <summary>Links existing groups as subgroups of a community.</summary>
    public Task<SubgroupLinkResult> LinkCommunitySubgroupsAsync(string community, IReadOnlyList<string> subgroups, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(community);
        ArgumentNullException.ThrowIfNull(subgroups);
        return ReadAsync(HttpMethod.Post, "v1/communities/subgroups/link",
            Json(new(community, subgroups), WireJson.Default.LinkSubgroupsRequest), WireJson.Default.SubgroupLinkResult, cancellationToken);
    }

    /// <summary>Unlinks subgroups from a community.</summary>
    public Task<SubgroupLinkResult> UnlinkCommunitySubgroupsAsync(string community, IReadOnlyList<string> subgroups, bool removeOrphanMembers = false, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(community);
        ArgumentNullException.ThrowIfNull(subgroups);
        return ReadAsync(HttpMethod.Post, "v1/communities/subgroups/unlink",
            Json(new(community, subgroups, removeOrphanMembers), WireJson.Default.UnlinkSubgroupsRequest), WireJson.Default.SubgroupLinkResult, cancellationToken);
    }

    /// <summary>Lists all participants across the linked groups of a community.</summary>
    public Task<GroupParticipant[]> GetCommunityParticipantsAsync(string community, CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Get, At("v1/communities/participants", community), null, WireJson.Default.GroupParticipantArray, cancellationToken);

    /// <summary>Removes participants from a community and its subgroups.</summary>
    public Task<ParticipantChange[]> RemoveCommunityParticipantsAsync(string community, IReadOnlyList<string> participants, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(community);
        ArgumentNullException.ThrowIfNull(participants);
        return ReadAsync(HttpMethod.Post, "v1/communities/participants/remove",
            Json(new(community, participants), WireJson.Default.RemoveCommunityParticipantsRequest), WireJson.Default.ParticipantChangeArray, cancellationToken);
    }
}
