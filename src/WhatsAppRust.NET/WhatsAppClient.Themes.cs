using WhatsAppRust.NET.Protocol;

using Theme = WhatsAppRust.NET.Protocol.Message.Types.ChatThemeSetting;

namespace WhatsAppRust.NET;

public sealed partial class WhatsAppClient
{
    /// <summary>Changes the colors and the wallpaper of a chat for everyone in it. Give both: what is left out may stay or go.</summary>
    /// <param name="colors">A color scheme of WhatsApp, such as <c>Royal-Blue@Tonal</c>.</param>
    public Task<SentMessage> SetThemeAsync(string chat, string? colors, Wallpaper? wallpaper = null, CancellationToken cancellationToken = default)
    {
        var theme = new Theme();
        if (!string.IsNullOrWhiteSpace(colors))
        {
            theme.ColorSchemeId = colors;
        }
        else if (wallpaper is null)
        {
            throw new ArgumentException("Provide the colors or the wallpaper.", nameof(colors));
        }

        wallpaper?.Write(theme);
        return SendThemeAsync(chat, theme, cancellationToken);
    }

    /// <summary>Changes the wallpaper of a chat, for everyone in it, to a picture.</summary>
    /// <param name="dim">How dark the picture gets, from 0 to 1.</param>
    public async Task<SentMessage> SetThemePictureAsync(string chat, byte[] picture, string? colors = null, float dim = 0, CancellationToken cancellationToken = default)
    {
        CheckThemed(chat);
        Wallpaper.CheckDim(dim);
        var file = await UploadAsync(picture, MediaKind.Wallpaper, cancellationToken).ConfigureAwait(false);
        return await SetThemeAsync(chat, colors, new Wallpaper(x => x.CustomImage = new()
        {
            DirectPath = file.DirectPath,
            MediaKey = Bytes(file.MediaKey),
            FileSha256 = Bytes(file.FileSha256),
            FileEncSha256 = Bytes(file.FileEncSha256),
            DimLevel = dim
        }), cancellationToken).ConfigureAwait(false);
    }

    /// <summary>Gives a chat its usual look back, for everyone in it.</summary>
    public Task<SentMessage> ClearThemeAsync(string chat, CancellationToken cancellationToken = default) =>
        SendThemeAsync(chat, new() { ClearTheme = true }, cancellationToken);

    private Task<SentMessage> SendThemeAsync(string chat, Theme theme, CancellationToken cancellationToken)
    {
        CheckThemed(chat);
        theme.SettingTimestampMs = DateTimeOffset.UtcNow.ToUnixTimeMilliseconds();
        return SendAsync(chat, new Message
        {
            ProtocolMessage = new() { Type = Message.Types.ProtocolMessage.Types.Type.ChatThemeSetting, ChatThemeSetting = theme }
        }, cancellationToken: cancellationToken);
    }

    private static void CheckThemed(string chat)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(chat);
        if (!chat.EndsWith("@s.whatsapp.net", StringComparison.Ordinal) && !chat.EndsWith("@lid", StringComparison.Ordinal) && !Jid.IsGroup(chat))
        {
            throw new ArgumentException("Only a chat with a person or a group has a theme.", nameof(chat));
        }
    }
}

/// <summary>What is behind the messages of a chat.</summary>
public sealed class Wallpaper
{
    private readonly Action<Theme> _write;

    internal Wallpaper(Action<Theme> write) => _write = write;

    /// <summary>The usual one of WhatsApp, with or without the drawings.</summary>
    public static Wallpaper Usual(bool drawings = true) => new(x => x.DefaultWallpaper = new() { IsDoodleEnabled = drawings });

    /// <summary>One color for the light mode and one for the dark, as 0xAARRGGBB.</summary>
    public static Wallpaper Color(uint light, uint dark, bool drawings = false) =>
        new(x => x.SolidColor = new() { BackgroundLightArgb = light, BackgroundDarkArgb = dark, IsDoodleEnabled = drawings });

    /// <summary>A picture of WhatsApp, such as <c>00002</c>.</summary>
    /// <param name="dim">How dark it gets, from 0 to 1.</param>
    public static Wallpaper Stock(string id, float dim = 0)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(id);
        CheckDim(dim);
        return new(x => x.StockImage = new() { StockImageId = id, DimLevel = dim });
    }

    /// <summary>A moving picture of WhatsApp.</summary>
    /// <param name="dim">How dark it gets, from 0 to 1.</param>
    public static Wallpaper Animated(string id, float dim = 0)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(id);
        CheckDim(dim);
        return new(x => x.AnimatedWallpaper = new() { AnimatedWallpaperId = id, DimLevel = dim });
    }

    internal void Write(Theme theme) => _write(theme);

    internal static void CheckDim(float dim)
    {
        if (dim is not (>= 0 and <= 1))
        {
            throw new ArgumentOutOfRangeException(nameof(dim), "From 0 to 1.");
        }
    }
}
