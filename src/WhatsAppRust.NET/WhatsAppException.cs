using System.Net;

namespace WhatsAppRust.NET;

/// <summary>The bridge or WhatsApp refused an operation. The status says why, and the message is the reason given.</summary>
public sealed class WhatsAppException : HttpRequestException
{
    internal WhatsAppException(HttpStatusCode status, string reason)
        : base(reason.Length == 0 ? $"The bridge answered {(int)status}." : reason, null, status)
    {
    }

    /// <summary>The number is not linked or not connected now: nothing was done, and it can be asked again later.</summary>
    public bool IsDisconnected => StatusCode == HttpStatusCode.Conflict;

    /// <summary>
    /// For a message: whether it may have reached WhatsApp without a confirmation. Look at the chat before sending it
    /// again; when false, it was not sent.
    /// </summary>
    public bool MayHaveBeenSent => StatusCode is HttpStatusCode.BadGateway or HttpStatusCode.GatewayTimeout;
}
