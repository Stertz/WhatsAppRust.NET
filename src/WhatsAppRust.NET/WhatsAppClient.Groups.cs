namespace WhatsAppRust.NET;

public sealed partial class WhatsAppClient
{
    /// <summary>The groups this account is in.</summary>
    public Task<Group[]> GetGroupsAsync(CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Get, "v1/groups", null, WireJson.Default.GroupArray, cancellationToken);

    public Task<Group> GetGroupAsync(string group, CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Get, At("v1/groups/info", group), null, WireJson.Default.Group, cancellationToken);

    /// <summary>Creates a group. Who only accepts invitations stays out of the participants of the answer.</summary>
    public Task<Group> CreateGroupAsync(string name, IReadOnlyList<string> participants, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(name);
        ArgumentNullException.ThrowIfNull(participants);
        return ReadAsync(HttpMethod.Post, "v1/groups", Json(new(name, participants), WireJson.Default.CreateGroupRequest), WireJson.Default.Group, cancellationToken);
    }

    public Task LeaveGroupAsync(string group, CancellationToken cancellationToken = default) =>
        DoAsync(HttpMethod.Post, "v1/groups/leave", Json(new(group), WireJson.Default.JidRequest), cancellationToken);

    /// <summary>Adds, removes, promotes or demotes people. The answer says how it went for each one.</summary>
    public Task<ParticipantChange[]> ChangeParticipantsAsync(string group, IReadOnlyList<string> participants, ParticipantAction action,
        CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(participants);
        var name = action switch
        {
            ParticipantAction.Add => "add",
            ParticipantAction.Remove => "remove",
            ParticipantAction.Promote => "promote",
            ParticipantAction.Demote => "demote",
            _ => throw new ArgumentOutOfRangeException(nameof(action))
        };
        return ReadAsync(HttpMethod.Post, At("v1/groups/participants", group), Json(new(participants, name), WireJson.Default.ParticipantsRequest),
            WireJson.Default.ParticipantChangeArray, cancellationToken);
    }

    /// <summary>Changes the name, the description and what members can do. Only what is given changes.</summary>
    public Task ChangeGroupAsync(string group, GroupSettings settings, CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(settings);
        return DoAsync(HttpMethod.Put, At("v1/groups/settings", group), Json(settings, WireJson.Default.GroupSettings), cancellationToken);
    }

    /// <summary>The link that lets people enter the group.</summary>
    public Task<string> GetInviteLinkAsync(string group, CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Get, At("v1/groups/invite", group), null, WireJson.Default.String, cancellationToken);

    /// <summary>Makes a new link; the one before stops working.</summary>
    public Task<string> ResetInviteLinkAsync(string group, CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Post, At("v1/groups/invite", group), null, WireJson.Default.String, cancellationToken);

    /// <summary>The group an invitation is for, without entering it.</summary>
    public Task<Group> GetInvitedGroupAsync(string link, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(link);
        return ReadAsync(HttpMethod.Get, $"v1/groups/invite/info?code={Uri.EscapeDataString(link)}", null, WireJson.Default.Group, cancellationToken);
    }

    /// <summary>Enters a group by its invitation, or asks to when an admin has to approve.</summary>
    public Task<JoinedGroup> JoinGroupAsync(string link, CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Post, "v1/groups/join", Json(new(link), WireJson.Default.JoinRequest), WireJson.Default.JoinedGroup, cancellationToken);

    /// <summary>Who waits for an admin to enter the group.</summary>
    public Task<MembershipRequest[]> GetMembershipRequestsAsync(string group, CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Get, At("v1/groups/requests", group), null, WireJson.Default.MembershipRequestArray, cancellationToken);

    public Task<ParticipantChange[]> AnswerMembershipRequestsAsync(string group, IReadOnlyList<string> people, bool approve, CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(people);
        return ReadAsync(HttpMethod.Post, At("v1/groups/requests", group), Json(new(people, approve), WireJson.Default.MembershipAnswer),
            WireJson.Default.ParticipantChangeArray, cancellationToken);
    }

    public Task RemoveGroupPictureAsync(string group, CancellationToken cancellationToken = default) =>
        DoAsync(HttpMethod.Delete, At("v1/groups/photo", group), null, cancellationToken);

    /// <summary>Changes the picture of a group, a JPEG.</summary>
    public Task SetGroupPictureAsync(string group, byte[] jpeg, CancellationToken cancellationToken = default) =>
        DoAsync(HttpMethod.Put, At("v1/groups/photo", group), Binary(jpeg), cancellationToken);

    /// <summary>Leaves a community.</summary>
    public Task LeaveCommunityAsync(string community, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(community);
        return DoAsync(HttpMethod.Post, "v1/communities/leave", Json(new(community), WireJson.Default.JidRequest), cancellationToken);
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

    /// <summary>Allows or disallows subgroup suggestions from non-admin members of a community.</summary>
    public Task SetCommunitySubgroupSuggestionsAsync(string community, bool enabled, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(community);
        return DoAsync(HttpMethod.Put, "v1/communities/suggestions",
            Json(new(community, enabled), WireJson.Default.SubgroupSuggestionsRequest), cancellationToken);
    }

    /// <summary>Returns the admin capabilities of this account for a newsletter channel.</summary>
    public Task<string[]> GetNewsletterAdminCapabilitiesAsync(string newsletter, CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Get, At("v1/newsletters/capabilities", newsletter), null, WireJson.Default.StringArray, cancellationToken);

    /// <summary>Returns the admin capabilities of this account for every newsletter channel it administers.</summary>
    public Task<Dictionary<string, string[]>> ListNewsletterAdminCapabilitiesAsync(CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Get, "v1/newsletters/capabilities/all", null, WireJson.Default.DictionaryStringStringArray, cancellationToken);
}
