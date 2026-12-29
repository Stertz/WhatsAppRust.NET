using System.Reflection;

namespace WhatsAppRust.NET.Tests;

/// <summary>What the inventory of whatsapp-rust says is available has to exist here.</summary>
public sealed class InventoryTests
{
    private static readonly string[] EventTypes = ["Message", "HistorySync", "ViewOnce", "Undecryptable", "Receipt", "ChatPresence", "Presence", "Pin",
        "Mute", "Archive", "MarkChatAsRead", "Star", "FavoriteSticker", "ForgetSticker", "DeleteForMe", "Favorites", "ClearChat", "DeleteChat", "LockChat",
        "StatusMute", "LinkPreviews", "KeepArchived", "CallOffer", "CallOfferNotice", "CallAccept",
        "CallReject", "CallTerminate", "AppStateSyncError", "Contact", "PushName", "BusinessName", "MediaRetry",
        "Group", "Picture", "About", "Label", "Labeled", "QuickReply", "Connection", "Replaced", "LoggedOut", "TemporaryBan", "Restriction",
        "ScheduledRevealed", "ScheduledPosted", "Theme",
        "CallLogHistory", "CallLogSync", "ChatAssignment", "ClientExpiration", "ClientOutdated", "CompanionCodeRequest", "ConnectFailure",
        "ContactNumberChanged", "ContactSyncRequested", "ContactUpdated", "DeviceAgent", "DeviceList", "DisappearingMode", "FullHistoryResponse",
        "IdentityChange", "LabelSublist", "NewsletterLive", "NoteEdit", "OfflineSyncCompleted", "OfflineSyncInterrupted", "OfflineSyncPreview",
        "OwnUsername", "PairPasskeyConfirmation", "PairPasskeyError", "PairPasskeyRequest", "PairingCodeRefresh", "RetiredPushName",
        "SelfPushName", "StatusPrivacy", "StreamError", "UsernameDelete", "UsernameSet"];

    [Fact]
    public void EveryAvailableItemHasItsMethodOrEvent()
    {
        var known = new[] { typeof(WhatsAppClient), typeof(WhatsAppBridge) }
            .SelectMany(x => x.GetMethods(BindingFlags.DeclaredOnly | BindingFlags.Instance | BindingFlags.Public)).Select(x => x.Name)
            .Concat(EventTypes).ToHashSet();
        var missing = File.ReadLines(Path.Combine(AppContext.BaseDirectory, "upstream-api.tsv")).Skip(1).Select(x => x.Split('\t'))
            .Where(x => x[1] == "complete").SelectMany(x => x[2].Split("; ").Where(name => !known.Contains(name)).Select(name => $"{x[0]}: {name}"));
        Assert.Empty(missing);
    }

    [Fact]
    public void EveryEventOfTheContractIsDocumented()
    {
        var page = File.ReadAllText(Path.Combine(AppContext.BaseDirectory, "events.md"));
        Assert.All(EventTypes, x => Assert.Contains($"`{x}`", page, StringComparison.Ordinal));
        var written = File.ReadLines(Path.Combine(AppContext.BaseDirectory, "events.ndjson"))
            .Select(x => System.Text.Json.JsonDocument.Parse(x).RootElement.GetProperty("type").GetString()!).Distinct();
        Assert.Empty(written.Except(EventTypes));
    }
}
