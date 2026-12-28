using System.Security.Cryptography;
using System.Text;

using Google.Protobuf;

using WhatsAppRust.NET.Protocol;

namespace WhatsAppRust.NET;

public sealed partial class WhatsAppClient
{
    /// <summary>Sends a poll. Keep the answer: its secret opens the votes, which come later as messages.</summary>
    /// <param name="choices">How many options each person can choose.</param>
    public Task<Poll> CreatePollAsync(string to, string question, IReadOnlyList<string> options, int choices = 1, CancellationToken cancellationToken = default) =>
        CreatePollCoreAsync(to, question, options, choices, null, cancellationToken);

    /// <summary>Sends a quiz poll with one correct answer. Keep the answer: its secret opens the votes.</summary>
    public Task<Poll> CreateQuizAsync(string to, string question, IReadOnlyList<string> options, int correctIndex, CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(options);
        ArgumentOutOfRangeException.ThrowIfNegative(correctIndex);
        ArgumentOutOfRangeException.ThrowIfGreaterThanOrEqual(correctIndex, options.Count);
        return CreatePollCoreAsync(to, question, options, 1, correctIndex, cancellationToken);
    }

    private async Task<Poll> CreatePollCoreAsync(string to, string question, IReadOnlyList<string> options, int choices, int? correctIndex, CancellationToken cancellationToken)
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
        if (correctIndex is { } index)
        {
            var correct = options[index];
            poll.PollType = Message.Types.PollType.Quiz;
            poll.CorrectAnswer = new()
            {
                OptionName = correct,
                OptionHash = Convert.ToHexStringLower(SHA256.HashData(Encoding.UTF8.GetBytes(correct)))
            };
        }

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

    /// <summary>Opens and aggregates encrypted poll votes by option, keeping the latest vote per voter.</summary>
    public Task<PollOptionVotes[]> AggregateVotesAsync(Poll poll, IReadOnlyList<IncomingMessage> votes, CancellationToken cancellationToken = default)
    {
        ArgumentNullException.ThrowIfNull(poll);
        ArgumentNullException.ThrowIfNull(votes);
        var encrypted = new EncryptedVoteRequest[votes.Count];
        for (var i = 0; i < votes.Count; i++)
        {
            var vote = votes[i] ?? throw new ArgumentException("A vote cannot be null.", nameof(votes));
            var closed = vote.Content.PollUpdateMessage?.Vote ?? throw new ArgumentException("Every message must be a vote.", nameof(votes));
            encrypted[i] = new(vote.Sender, closed.EncPayload.ToByteArray(), closed.EncIv.ToByteArray());
        }

        var request = new AggregateVotesRequest(poll.Reference.Id, poll.Reference.Author, poll.Secret, poll.Options, encrypted);
        return ReadAsync(HttpMethod.Post, "v1/polls/aggregate-votes", Json(request, WireJson.Default.AggregateVotesRequest),
            WireJson.Default.PollOptionVotesArray, cancellationToken);
    }
}
