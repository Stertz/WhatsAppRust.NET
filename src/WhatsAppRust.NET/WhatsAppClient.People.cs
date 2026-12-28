using System.Net;

namespace WhatsAppRust.NET;

public sealed partial class WhatsAppClient
{
    /// <summary>The names known for each person: from the address book, the one the person chose and the one of the business.</summary>
    public Task<Contact[]> GetContactsAsync(CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Get, "v1/contacts", null, WireJson.Default.ContactArray, cancellationToken);

    /// <summary>Which phone numbers use WhatsApp, and the JID of each. Give them with the country code.</summary>
    public Task<PhoneNumber[]> CheckPhonesAsync(IReadOnlyList<string> phones, CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(phones);
        return ReadAsync(HttpMethod.Post, "v1/users/on-whatsapp", Json(new(phones), WireJson.Default.PhonesRequest), WireJson.Default.PhoneNumberArray, cancellationToken);
    }

    /// <summary>The about text and the business name of people, by JID.</summary>
    public Task<Dictionary<string, UserInfo>> GetUsersAsync(IReadOnlyList<string> jids, CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(jids);
        return ReadAsync(HttpMethod.Post, "v1/users/info", Json(new(jids), WireJson.Default.UsersRequest), WireJson.Default.DictionaryStringUserInfo, cancellationToken);
    }

    /// <summary>The picture of a person or a group; null when there is none or it is hidden from this account.</summary>
    public async Task<Picture?> GetPictureAsync(string jid, bool preview = false, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(jid);
        try
        {
            return await ReadAsync(HttpMethod.Post, "v1/users/profile-picture", Json(new(jid, preview), WireJson.Default.PictureRequest),
                WireJson.Default.Picture, cancellationToken).ConfigureAwait(false);
        }
        catch (WhatsAppException error) when (error.StatusCode == HttpStatusCode.NotFound)
        {
            return null;
        }
    }

    /// <summary>Starts to receive the Presence events of a person: online, and last seen when they allow it.</summary>
    public Task SubscribePresenceAsync(string jid, CancellationToken cancellationToken = default) =>
        DoAsync(HttpMethod.Post, "v1/users/presence/subscribe", Json(new(jid), WireJson.Default.JidRequest), cancellationToken);

    public Task UnsubscribePresenceAsync(string jid, CancellationToken cancellationToken = default) =>
        DoAsync(HttpMethod.Post, "v1/users/presence/unsubscribe", Json(new(jid), WireJson.Default.JidRequest), cancellationToken);

    /// <summary>Saves a phone number in the address book of the account, or changes its name.</summary>
    /// <param name="onPhone">Also saves it in the address book of the phone.</param>
    public Task SaveContactAsync(string jid, string fullName, string? firstName = null, bool onPhone = false, CancellationToken cancellationToken = default) =>
        DoAsync(HttpMethod.Put, "v1/contacts", Json(new(jid, fullName, firstName, onPhone), WireJson.Default.ContactRequest), cancellationToken);

    public Task RemoveContactAsync(string jid, CancellationToken cancellationToken = default) =>
        DoAsync(HttpMethod.Delete, At("v1/contacts", jid), null, cancellationToken);

    /// <summary>Shows this account as online or not. While it is online, the phone does not notify new messages.</summary>
    public Task SetPresenceAsync(bool online, CancellationToken cancellationToken = default) =>
        DoAsync(HttpMethod.Post, "v1/presence", Json(new(online ? "available" : "unavailable"), WireJson.Default.PresenceRequest), cancellationToken);

    /// <summary>Shows in a chat that this account is typing, recording, or no longer.</summary>
    public Task SetTypingAsync(string chat, TypingState state, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(chat);
        return DoAsync(HttpMethod.Post, "v1/chats/presence", Json(new(chat, state == TypingState.Paused ? "paused" : "composing",
            state == TypingState.Recording ? "audio" : ""), WireJson.Default.TypingRequest), cancellationToken);
    }

    /// <summary>The number, the private id and the name of the linked account, without asking WhatsApp. Empty before linking.</summary>
    public Task<Profile> GetProfileAsync(CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Get, "v1/profile", null, WireJson.Default.Profile, cancellationToken);

    /// <summary>Changes the name people without this number in the address book see.</summary>
    public Task SetNameAsync(string name, CancellationToken cancellationToken = default) =>
        DoAsync(HttpMethod.Put, "v1/profile/name", Json(new(name), WireJson.Default.TextRequest), cancellationToken);

    /// <summary>Changes the about text; an empty one takes it away.</summary>
    public Task SetAboutAsync(string text, CancellationToken cancellationToken = default) =>
        DoAsync(HttpMethod.Put, "v1/profile/about", Json(new(text), WireJson.Default.TextRequest), cancellationToken);

    /// <summary>Sets the expiring text status (note) of the account, with optional emoji and duration.</summary>
    public Task SetTextStatusAsync(string? text, string? emoji = null, TimeSpan? expiresAfter = null, CancellationToken cancellationToken = default)
    {
        if (string.IsNullOrWhiteSpace(text) && string.IsNullOrWhiteSpace(emoji))
        {
            throw new ArgumentException("Provide text or an emoji.", nameof(text));
        }

        ulong? seconds = null;
        if (expiresAfter is { } duration)
        {
            if (duration < TimeSpan.FromSeconds(1))
            {
                throw new ArgumentOutOfRangeException(nameof(expiresAfter), "Expiry must be at least one second.");
            }

            seconds = checked((ulong)duration.TotalSeconds);
        }

        return DoAsync(HttpMethod.Put, "v1/profile/text-status", Json(new(text, emoji, seconds), WireJson.Default.TextStatusRequest), cancellationToken);
    }

    /// <summary>Removes the expiring text status (note) of the account.</summary>
    public Task ClearTextStatusAsync(CancellationToken cancellationToken = default) =>
        DoAsync(HttpMethod.Delete, "v1/profile/text-status", null, cancellationToken);

    /// <summary>Looks up a WhatsApp account by its Meta username, with an optional username key (PIN).</summary>
    public Task<UsernameLookupResult> FindByUsernameAsync(string username, string? key = null, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(username);
        return ReadAsync(HttpMethod.Post, "v1/users/username", Json(new(username, key), WireJson.Default.UsernameQueryRequest),
            WireJson.Default.UsernameLookupResult, cancellationToken);
    }

    public Task RemoveProfilePictureAsync(CancellationToken cancellationToken = default) =>
        DoAsync(HttpMethod.Delete, "v1/profile/photo", null, cancellationToken);

    /// <summary>Makes the messages of new chats disappear after some time; zero stops it.</summary>
    public Task SetDefaultDisappearingAsync(TimeSpan after, CancellationToken cancellationToken = default) =>
        DoAsync(HttpMethod.Put, "v1/profile/disappearing", Json(new(checked((uint)after.TotalSeconds)), WireJson.Default.SecondsRequest), cancellationToken);

    /// <summary>Whether WhatsApp keeps this account from starting chats for a while. The Restriction event tells when it changes.</summary>
    public Task<AccountRestriction> GetRestrictionAsync(CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Get, "v1/account/restriction", null, WireJson.Default.AccountRestriction, cancellationToken);

    /// <summary>How many chats this account can still start.</summary>
    public Task<NewChatLimit> GetNewChatLimitAsync(CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Get, "v1/account/new-chats", null, WireJson.Default.NewChatLimit, cancellationToken);

    /// <summary>What WhatsApp says about the linked number.</summary>
    public Task<Account> GetAccountAsync(CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Get, "v1/account", null, WireJson.Default.Account, cancellationToken);

    /// <summary>Changes the picture of the account, a JPEG.</summary>
    public Task SetProfilePictureAsync(byte[] jpeg, CancellationToken cancellationToken = default) =>
        DoAsync(HttpMethod.Put, "v1/profile/photo", Binary(jpeg), cancellationToken);

    /// <summary>The privacy settings of the account, such as <c>last</c>: <c>contacts</c>, in the words of WhatsApp.</summary>
    public Task<Dictionary<string, string>> GetPrivacyAsync(CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Get, "v1/privacy", null, WireJson.Default.DictionaryStringString, cancellationToken);

    /// <summary>Changes one privacy setting, with the names <see cref="GetPrivacyAsync"/> gives.</summary>
    public Task SetPrivacyAsync(string category, string value, CancellationToken cancellationToken = default) =>
        DoAsync(HttpMethod.Put, "v1/privacy", Json(new(category, value), WireJson.Default.PrivacyRequest), cancellationToken);

    /// <summary>Updates the disallowed list (contact exceptions) for a privacy category and returns the new dhash.</summary>
    public Task<DisallowedListResult> SetPrivacyDisallowedListAsync(string category, string dhash, IReadOnlyList<DisallowedListUserEntry> users, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(category);
        ArgumentNullException.ThrowIfNull(dhash);
        ArgumentNullException.ThrowIfNull(users);
        return ReadAsync(HttpMethod.Put, "v1/privacy/disallowed",
            Json(new(category, dhash, users), WireJson.Default.DisallowedListRequest), WireJson.Default.DisallowedListResult, cancellationToken);
    }

    public Task<BlockedPerson[]> GetBlockedAsync(CancellationToken cancellationToken = default) =>
        ReadAsync(HttpMethod.Get, "v1/blocked", null, WireJson.Default.BlockedPersonArray, cancellationToken);

    public Task SetBlockedAsync(string jid, bool blocked, CancellationToken cancellationToken = default) =>
        DoAsync(HttpMethod.Put, "v1/blocked", Json(new(jid, blocked), WireJson.Default.BlockRequest), cancellationToken);
}
