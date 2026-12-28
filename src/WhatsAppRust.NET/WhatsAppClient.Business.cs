using System.Net;

namespace WhatsAppRust.NET;

public sealed partial class WhatsAppClient
{
    /// <summary>What a business says about itself; null when the number is not of a business.</summary>
    public async Task<BusinessProfile?> GetBusinessProfileAsync(string jid, CancellationToken cancellationToken = default)
    {
        try
        {
            return await ReadAsync(HttpMethod.Get, At("v1/business/profile", jid), null, WireJson.Default.BusinessProfile, cancellationToken).ConfigureAwait(false);
        }
        catch (WhatsAppException error) when (error.StatusCode == HttpStatusCode.NotFound)
        {
            return null;
        }
    }

    /// <summary>A page of the products a business sells.</summary>
    /// <param name="after">The <see cref="CatalogPage.After"/> of the page before.</param>
    public Task<CatalogPage> GetCatalogAsync(string jid, string? after = null, CancellationToken cancellationToken = default) =>
        GetCatalogAsync(jid, after, null, cancellationToken);

    /// <summary>A page of the products a business sells, with an optional catalog visitor token.</summary>
    public Task<CatalogPage> GetCatalogAsync(string jid, string? after, string? visitorToken, CancellationToken cancellationToken = default)
    {
        var path = At("v1/business/catalog", jid);
        if (after is not null)
        {
            path += $"&after={Uri.EscapeDataString(after)}";
        }

        if (visitorToken is not null)
        {
            path += $"&visitorToken={Uri.EscapeDataString(visitorToken)}";
        }

        return ReadAsync(HttpMethod.Get, path, null, WireJson.Default.CatalogPage, cancellationToken);
    }

    /// <summary>Fetches product collections of a WhatsApp Business catalog.</summary>
    public Task<BusinessCollectionsPage> GetBusinessCollectionsAsync(string jid, string? after = null, string? visitorToken = null, CancellationToken cancellationToken = default)
    {
        var path = At("v1/business/collections", jid);
        if (after is not null)
        {
            path += $"&after={Uri.EscapeDataString(after)}";
        }

        if (visitorToken is not null)
        {
            path += $"&visitorToken={Uri.EscapeDataString(visitorToken)}";
        }

        return ReadAsync(HttpMethod.Get, path, null, WireJson.Default.BusinessCollectionsPage, cancellationToken);
    }

    /// <summary>Fetches details of a WhatsApp Business order.</summary>
    public Task<BusinessOrder> GetBusinessOrderAsync(string jid, string orderId, string token, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(orderId);
        ArgumentException.ThrowIfNullOrWhiteSpace(token);
        return ReadAsync(HttpMethod.Get,
            $"{At("v1/business/order", jid)}&orderId={Uri.EscapeDataString(orderId)}&token={Uri.EscapeDataString(token)}",
            null, WireJson.Default.BusinessOrder, cancellationToken);
    }

    /// <summary>Updates this account's WhatsApp Business profile fields.</summary>
    public Task UpdateBusinessProfileAsync(BusinessProfileUpdate update, CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(update);
        return DoAsync(HttpMethod.Put, "v1/business/profile", Json(update, WireJson.Default.BusinessProfileUpdate), cancellationToken);
    }

    /// <summary>Sets the WhatsApp Business profile cover photo from an uploaded token.</summary>
    public Task SetBusinessCoverPhotoAsync(string id, string token, long timestampUnixSeconds, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(id);
        ArgumentException.ThrowIfNullOrWhiteSpace(token);
        return DoAsync(HttpMethod.Put, "v1/business/cover-photo",
            Json(new(id, token, timestampUnixSeconds), WireJson.Default.CoverPhotoRequest), cancellationToken);
    }

    /// <summary>Removes the WhatsApp Business profile cover photo.</summary>
    public Task RemoveBusinessCoverPhotoAsync(string id, CancellationToken cancellationToken = default) =>
        DoAsync(HttpMethod.Delete, ById("v1/business/cover-photo", id), null, cancellationToken);

    /// <summary>Checks whether chat assignment state has finished syncing.</summary>
    public Task<ChatAssignmentsReadiness> GetChatAssignmentsReadinessAsync(CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Get, "v1/business/assignments/readiness", null, WireJson.Default.ChatAssignmentsReadiness, cancellationToken);

    /// <summary>Lists WhatsApp Business agents synced to this account.</summary>
    public Task<AgentsSnapshot> GetBusinessAgentsAsync(bool onlyIfComplete = false, CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Get, $"v1/business/agents?onlyIfComplete={(onlyIfComplete ? "true" : "false")}", null,
            WireJson.Default.AgentsSnapshot, cancellationToken);

    /// <summary>Gets the agent assigned to a chat.</summary>
    public Task<AssignedAgentSnapshot> GetAssignedAgentAsync(string chat, bool onlyIfComplete = false, CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Get, $"{At("v1/business/assignments/chat", chat)}&onlyIfComplete={(onlyIfComplete ? "true" : "false")}", null,
            WireJson.Default.AssignedAgentSnapshot, cancellationToken);

    /// <summary>Gets all chats assigned to a business agent.</summary>
    public Task<AssignedChatsSnapshot> GetAssignedChatsAsync(string agentId, bool onlyIfComplete = false, CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Get, $"{ById("v1/business/assignments/agent", agentId)}&onlyIfComplete={(onlyIfComplete ? "true" : "false")}", null,
            WireJson.Default.AssignedChatsSnapshot, cancellationToken);

    /// <summary>Assigns a chat to a business agent.</summary>
    public Task AssignChatAsync(string chat, string agentId, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(chat);
        ArgumentException.ThrowIfNullOrWhiteSpace(agentId);
        return DoAsync(HttpMethod.Put, "v1/business/assignments", Json(new(chat, agentId), WireJson.Default.AssignChatRequest), cancellationToken);
    }

    /// <summary>Unassigns a chat from its business agent.</summary>
    public Task UnassignChatAsync(string chat, CancellationToken cancellationToken = default) =>
        DoAsync(HttpMethod.Delete, At("v1/business/assignments", chat), null, cancellationToken);

    /// <summary>The labels of WhatsApp Business and the chats of each one, as synced so far.</summary>
    public Task<ChatLabel[]> GetLabelsAsync(CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Get, "v1/labels", null, WireJson.Default.ChatLabelArray, cancellationToken);

    /// <summary>Returns all chat labels (including predefined and inactive) with full metadata.</summary>
    public Task<FullChatLabel[]> GetAllLabelsAsync(CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Get, "v1/labels/all", null, WireJson.Default.FullChatLabelArray, cancellationToken);

    /// <summary>Creates a label, or changes the one with the id.</summary>
    /// <param name="id">A number, as text, that no other label has.</param>
    /// <param name="color">A position in the colors of WhatsApp, from 0 to 19.</param>
    public Task SaveLabelAsync(string id, string name, int color, CancellationToken cancellationToken = default) =>
        DoAsync(HttpMethod.Put, "v1/labels", Json(new(id, name, color), WireJson.Default.LabelRequest), cancellationToken);

    /// <summary>Writes a full chat label definition with all optional metadata fields.</summary>
    public Task WriteLabelAsync(FullChatLabelInput label, CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(label);
        return DoAsync(HttpMethod.Put, "v1/labels/full", Json(label, WireJson.Default.FullChatLabelInput), cancellationToken);
    }

    /// <summary>Rebuilds the local labels state from WhatsApp app-state sync.</summary>
    public Task<LabelsRebuildResult> RebuildLabelsAsync(CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Post, "v1/labels/rebuild", null, WireJson.Default.LabelsRebuildResult, cancellationToken);

    public Task DeleteLabelAsync(string id, CancellationToken cancellationToken = default) =>
        DoAsync(HttpMethod.Delete, ById("v1/labels", id), null, cancellationToken);

    /// <summary>Puts a label on a chat or on one of its messages, or takes it away.</summary>
    public Task SetLabelAsync(string labelId, string chat, bool on, string? messageId = null, CancellationToken cancellationToken = default) =>
        DoAsync(HttpMethod.Put, "v1/labels/use", Json(new(labelId, chat, messageId, on), WireJson.Default.UseLabelRequest), cancellationToken);

    /// <summary>Creates a quick reply of WhatsApp Business, or changes the one with the id.</summary>
    /// <param name="shortcut">What is typed after the slash.</param>
    public Task SaveQuickReplyAsync(string id, string shortcut, string message, IReadOnlyList<string>? keywords = null, CancellationToken cancellationToken = default) =>
        DoAsync(HttpMethod.Put, "v1/quick-replies", Json(new(id, shortcut, message, keywords ?? []), WireJson.Default.QuickReplyRequest), cancellationToken);

    public Task DeleteQuickReplyAsync(string id, CancellationToken cancellationToken = default) =>
        DoAsync(HttpMethod.Delete, ById("v1/quick-replies", id), null, cancellationToken);

    /// <summary>Lists available Meta AI / WhatsApp bots.</summary>
    public Task<BotList> ListBotsAsync(CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Get, "v1/bots", null, WireJson.Default.BotList, cancellationToken);

    /// <summary>Returns the cached Hatch bot profile, or null if unavailable.</summary>
    public async Task<HatchBotProfile?> GetHatchBotProfileAsync(CancellationToken cancellationToken = default)
    {
        using var response = await SendRequestAsync(HttpMethod.Get, "v1/bots/hatch", null, HttpCompletionOption.ResponseContentRead, cancellationToken).ConfigureAwait(false);
        return await System.Net.Http.Json.HttpContentJsonExtensions.ReadFromJsonAsync(response.Content, WireJson.Default.HatchBotProfile, cancellationToken).ConfigureAwait(false);
    }

    /// <summary>Fetches this account's own Meta username via MEX, or null if none is set.</summary>
    public async Task<OwnUsername?> GetOwnUsernameAsync(CancellationToken cancellationToken = default)
    {
        using var response = await SendRequestAsync(HttpMethod.Get, "v1/account/username", null, HttpCompletionOption.ResponseContentRead, cancellationToken).ConfigureAwait(false);
        return await System.Net.Http.Json.HttpContentJsonExtensions.ReadFromJsonAsync(response.Content, WireJson.Default.OwnUsername, cancellationToken).ConfigureAwait(false);
    }

    private static string ById(string path, string id)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(id);
        return $"{path}?id={Uri.EscapeDataString(id)}";
    }
}
