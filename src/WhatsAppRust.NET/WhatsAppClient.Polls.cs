using System.Security.Cryptography;
using System.Text;

using Google.Protobuf;

using WhatsAppRust.NET.Protocol;

namespace WhatsAppRust.NET;

public sealed partial class WhatsAppClient
{
    /// <summary>Sends a poll. Keep the answer: its secret opens the votes, which come later as messages.</summary>
    /// <param name="choices">How many options each person can choose.</param>
    public async Task<Poll> CreatePollAsync(string to, string question, IReadOnlyList<string> options, int choices = 1, CancellationToken cancellationToken = default)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(question);
        ArgumentNullException.ThrowIfNull(options);
        if (options.Count is < 2 or > 12 || options.Distinct().Count() != options.Count || options.Any(string.IsNullOrWhiteSpace))
        {
            throw new ArgumentException("A poll has from 2 to 12 different options.", nameof(options));
        }

        ArgumentOutOfRangeException.ThrowIfLessThan(choices, 1);
        ArgumentOutOfRangeException.ThrowIfGreaterThan(choices, options.Count);
        var poll = new Message.Types.PollCreationMessage { Name = question, SelectableOptionsCount = (uint)choices };
        poll.Options.AddRange(options.Select(x => new Message.Types.PollCreationMessage.Types.Option { OptionName = x }));
        var secret = RandomNumberGenerator.GetBytes(32);
        var message = new Message { MessageContextInfo = new() { MessageSecret = ByteString.CopyFrom(secret) } };
        if (choices == 1)
        {
            message.PollCreationMessageV3 = poll;
        }
        else
        {
            message.PollCreationMessage = poll;
        }

        var sent = await SendAsync(to, message, cancellationToken: cancellationToken).ConfigureAwait(false);
        return new(new(to, sent.Id, true), secret, [.. options]);
    }

    /// <summary>Votes with the whole choice of the account; without options the vote is taken back.</summary>
    public Task VotePollAsync(Poll poll, IReadOnlyList<string> options, CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(poll);
        return VotePollAsync(poll.Reference, poll.Secret, options, cancellationToken);
    }

    /// <summary>
    /// Opens a vote, which arrives encrypted as a message with a PollUpdateMessage: the whole choice of who sent it, in
    /// place of the one before. Empty when the person took the vote back.
    /// </summary>
    public async Task<string[]> OpenVoteAsync(Poll poll, IncomingMessage vote, CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(poll);
        ArgumentNullException.ThrowIfNull(vote);
        var closed = vote.Content.PollUpdateMessage?.Vote ?? throw new ArgumentException("The message is not a vote.", nameof(vote));
        var request = new OpenVoteRequest(poll.Reference.Id, poll.Reference.Author, vote.Sender, poll.Secret, closed.EncPayload.ToByteArray(), closed.EncIv.ToByteArray());
        var chosen = await ReadAsync(HttpMethod.Post, "v1/polls/open-vote", Json(request, WireJson.Default.OpenVoteRequest),
            WireJson.Default.ByteArrayArray, cancellationToken).ConfigureAwait(false);
        // WhatsApp names an option by the hash of its text.
        return [.. poll.Options.Where(x => chosen.Any(hash => hash.AsSpan().SequenceEqual(SHA256.HashData(Encoding.UTF8.GetBytes(x)))))];
    }
}
