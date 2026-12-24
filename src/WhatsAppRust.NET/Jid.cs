namespace WhatsAppRust.NET;

/// <summary>The addresses WhatsApp gives to people, groups and the status updates.</summary>
public static class Jid
{
    /// <summary>Where status updates are sent to and come from.</summary>
    public const string Status = "status@broadcast";

    /// <summary>
    /// The address of a phone number with its country code; anything but digits is ignored. Some countries have numbers
    /// WhatsApp writes in another way: <see cref="WhatsAppClient.CheckPhonesAsync"/> gives the exact one.
    /// </summary>
    public static string FromPhone(string phone)
    {
        ArgumentNullException.ThrowIfNull(phone);
        var digits = string.Concat(phone.Where(char.IsAsciiDigit));
        return digits.Length > 0 ? digits + "@s.whatsapp.net" : throw new ArgumentException("Provide a phone number.", nameof(phone));
    }

    public static bool IsGroup(string jid)
    {
        ArgumentNullException.ThrowIfNull(jid);
        return jid.EndsWith("@g.us", StringComparison.Ordinal);
    }
}
