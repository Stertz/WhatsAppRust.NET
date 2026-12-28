using Google.Protobuf;

using WhatsAppRust.NET.Protocol;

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

    /// <summary>Adds participants to a group and shares recent group history messages with opted-in receivers.</summary>
    public Task<GroupHistoryAddResult> AddParticipantsWithHistoryAsync(string group, IReadOnlyList<string> participants,
        IReadOnlyList<string> optedInReceivers, IReadOnlyList<WebMessageInfo> historyMessages, CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(participants);
        ArgumentNullException.ThrowIfNull(optedInReceivers);
        ArgumentNullException.ThrowIfNull(historyMessages);
        var encoded = historyMessages.Select(x => Convert.ToBase64String(x.ToByteArray())).ToArray();
        return ReadAsync(HttpMethod.Post, At("v1/groups/participants/with-history", group),
            Json(new(participants, optedInReceivers, encoded), WireJson.Default.AddParticipantsWithHistoryRequest),
            WireJson.Default.GroupHistoryAddResult, cancellationToken);
    }

    /// <summary>Removes participants from a group and any linked community groups.</summary>
    public Task<ParticipantChange[]> RemoveParticipantsIncludingLinkedAsync(string group, IReadOnlyList<string> participants,
        CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(participants);
        return ReadAsync(HttpMethod.Post, At("v1/groups/participants/remove-linked", group),
            Json(new(participants), WireJson.Default.PeopleListRequest), WireJson.Default.ParticipantChangeArray, cancellationToken);
    }

    /// <summary>Shares recent group history messages with recently joined group members.</summary>
    public Task<GroupHistoryShareOutcome> ShareGroupHistoryWithMembersAsync(string group, IReadOnlyList<string> receivers,
        IReadOnlyList<WebMessageInfo> historyMessages, CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(receivers);
        ArgumentNullException.ThrowIfNull(historyMessages);
        var encoded = historyMessages.Select(x => Convert.ToBase64String(x.ToByteArray())).ToArray();
        return ReadAsync(HttpMethod.Post, At("v1/groups/history/share", group),
            Json(new(receivers, encoded), WireJson.Default.ShareGroupHistoryRequest),
            WireJson.Default.GroupHistoryShareOutcome, cancellationToken);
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

    /// <summary>Enters a group using an invite-v4 message payload.</summary>
    public Task<JoinedGroup> JoinGroupV4Async(string group, string code, long expirationUnixSeconds, string adminJid, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(group);
        ArgumentException.ThrowIfNullOrWhiteSpace(code);
        ArgumentException.ThrowIfNullOrWhiteSpace(adminJid);
        return ReadAsync(HttpMethod.Post, "v1/groups/join-v4",
            Json(new(group, code, expirationUnixSeconds, adminJid), WireJson.Default.JoinGroupV4Request), WireJson.Default.JoinedGroup, cancellationToken);
    }

    /// <summary>Who waits for an admin to enter the group.</summary>
    public Task<MembershipRequest[]> GetMembershipRequestsAsync(string group, CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Get, At("v1/groups/requests", group), null, WireJson.Default.MembershipRequestArray, cancellationToken);

    public Task<ParticipantChange[]> AnswerMembershipRequestsAsync(string group, IReadOnlyList<string> people, bool approve, CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(people);
        return ReadAsync(HttpMethod.Post, At("v1/groups/requests", group), Json(new(people, approve), WireJson.Default.MembershipAnswer),
            WireJson.Default.ParticipantChangeArray, cancellationToken);
    }

    /// <summary>Cancels pending membership join requests for the given people.</summary>
    public Task<ParticipantChange[]> CancelMembershipRequestsAsync(string group, IReadOnlyList<string> people, CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(people);
        return ReadAsync(HttpMethod.Post, At("v1/groups/requests/cancel", group), Json(new(people), WireJson.Default.PeopleListRequest),
            WireJson.Default.ParticipantChangeArray, cancellationToken);
    }

    /// <summary>Revokes pending group invite request codes for the given people.</summary>
    public Task<ParticipantChange[]> RevokeMembershipRequestCodeAsync(string group, IReadOnlyList<string> people, CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(people);
        return ReadAsync(HttpMethod.Post, At("v1/groups/requests/revoke", group), Json(new(people), WireJson.Default.PeopleListRequest),
            WireJson.Default.ParticipantChangeArray, cancellationToken);
    }

    public Task RemoveGroupPictureAsync(string group, CancellationToken cancellationToken = default) =>
        DoAsync(HttpMethod.Delete, At("v1/groups/photo", group), null, cancellationToken);

    /// <summary>Changes the picture of a group, a JPEG.</summary>
    public Task SetGroupPictureAsync(string group, byte[] jpeg, CancellationToken cancellationToken = default) =>
        DoAsync(HttpMethod.Put, At("v1/groups/photo", group), Binary(jpeg), cancellationToken);

    /// <summary>Fetches profile pictures for multiple groups in a single batch query.</summary>
    public Task<GroupProfilePicture[]> GetGroupPicturesAsync(IReadOnlyList<string> groups, bool preview = false, CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(groups);
        return ReadAsync(HttpMethod.Post, "v1/groups/photos", Json(new(groups, preview), WireJson.Default.GroupPicturesBatchRequest),
            WireJson.Default.GroupProfilePictureArray, cancellationToken);
    }

    /// <summary>Acknowledges a group notification/membership change.</summary>
    public Task AcknowledgeGroupAsync(string group, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(group);
        return DoAsync(HttpMethod.Post, "v1/groups/acknowledge", Json(new(group), WireJson.Default.JidRequest), cancellationToken);
    }

    /// <summary>Fetches metadata for multiple groups in one batch request.</summary>
    public Task<GroupMetadataLookup[]> GetGroupsMetadataBatchAsync(IReadOnlyList<string> groups, CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(groups);
        return ReadAsync(HttpMethod.Post, "v1/groups/metadata/batch", Json(new(groups), WireJson.Default.UsersRequest),
            WireJson.Default.GroupMetadataLookupArray, cancellationToken);
    }

    /// <summary>Fetches lightweight overviews for multiple groups in one batch request.</summary>
    public Task<GroupOverviewLookup[]> GetGroupOverviewsAsync(IReadOnlyList<string> groups, CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(groups);
        return ReadAsync(HttpMethod.Post, "v1/groups/overviews", Json(new(groups), WireJson.Default.UsersRequest),
            WireJson.Default.GroupOverviewLookupArray, cancellationToken);
    }

    /// <summary>Returns cached or freshly queried routing information for a group.</summary>
    public Task<GroupRoutingInfo> GetGroupRoutingInfoAsync(string group, CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Get, At("v1/groups/routing", group), null, WireJson.Default.GroupRoutingInfo, cancellationToken);

    /// <summary>Fetches messages reported to group admins.</summary>
    public Task<ReportedGroupMessages> GetReportedGroupMessagesAsync(string group, CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Get, At("v1/groups/reports", group), null, WireJson.Default.ReportedGroupMessages, cancellationToken);

    /// <summary>Reports messages to group admins.</summary>
    public Task ReportGroupMessagesAsync(string group, IReadOnlyList<string> messageIds, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(group);
        ArgumentNullException.ThrowIfNull(messageIds);
        return DoAsync(HttpMethod.Post, "v1/groups/reports", Json(new(group, messageIds), WireJson.Default.ReportGroupMessagesRequest), cancellationToken);
    }

    /// <summary>Sets or clears this account's own member label in a group and returns the sent message ID.</summary>
    public Task<string> UpdateGroupMemberLabelAsync(string group, string label, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(group);
        ArgumentNullException.ThrowIfNull(label);
        return ReadAsync(HttpMethod.Put, "v1/groups/member-label", Json(new(group, label), WireJson.Default.MemberLabelRequest),
            WireJson.Default.String, cancellationToken);
    }
}
