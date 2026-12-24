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

    /// <summary>Changes the picture of a group, a JPEG.</summary>
    public Task SetGroupPictureAsync(string group, byte[] jpeg, CancellationToken cancellationToken = default) =>
        DoAsync(HttpMethod.Put, At("v1/groups/photo", group), Binary(jpeg), cancellationToken);
}
