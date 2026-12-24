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
        ReadAsync(HttpMethod.Get, At("v1/business/catalog", jid) + (after is null ? "" : $"&after={Uri.EscapeDataString(after)}"), null,
            WireJson.Default.CatalogPage, cancellationToken);

    /// <summary>The labels of WhatsApp Business and the chats of each one, as synced so far.</summary>
    public Task<ChatLabel[]> GetLabelsAsync(CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Get, "v1/labels", null, WireJson.Default.ChatLabelArray, cancellationToken);

    /// <summary>Creates a label, or changes the one with the id.</summary>
    /// <param name="id">A number, as text, that no other label has.</param>
    /// <param name="color">A position in the colors of WhatsApp, from 0 to 19.</param>
    public Task SaveLabelAsync(string id, string name, int color, CancellationToken cancellationToken = default) =>
        DoAsync(HttpMethod.Put, "v1/labels", Json(new(id, name, color), WireJson.Default.LabelRequest), cancellationToken);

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

    private static string ById(string path, string id)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(id);
        return $"{path}?id={Uri.EscapeDataString(id)}";
    }
}
