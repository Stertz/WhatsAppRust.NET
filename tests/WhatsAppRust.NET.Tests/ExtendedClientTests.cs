using System.Diagnostics;
using System.Net;
using System.Net.Sockets;
using System.Text;

using WhatsAppRust.NET.Protocol;

namespace WhatsAppRust.NET.Tests;

public sealed class ExtendedClientTests
{
    private const string Ana = "15550100@s.whatsapp.net", Team = "444@g.us", Sub = "555@g.us", Private = "77@lid", Channel = "123@newsletter";
    private const string MetaJson = """
        {"jid":"123@newsletter","name":"News","description":"Daily","subscriberCount":10,"verification":"verified","state":"active","pictureUrl":null,"previewUrl":null,"inviteCode":"INV","role":"owner","creationTime":1700000000,"muted":false,"followerActivityMuted":false}
        """;
    private const string GroupJson = """{"jid":"444@g.us","name":"Team","topic":"Info","participants":[{"jid":"77@lid","phoneNumber":null,"isAdmin":true,"isSuperAdmin":true}]}""";

    private readonly FakeBridge _bridge = new();
    private readonly WhatsAppClient _client;

    public ExtendedClientTests() => _client = _bridge.Client();

    private static CancellationToken Ct => TestContext.Current.CancellationToken;

    [Fact]
    public async Task NewslettersCoverEveryOperation()
    {
        _bridge
            .On("GET /v1/newsletters", $"[{MetaJson}]")
            .On("POST /v1/newsletters", MetaJson)
            .On("PUT /v1/newsletters?jid=123%40newsletter", MetaJson)
            .On("DELETE /v1/newsletters?jid=123%40newsletter", status: HttpStatusCode.NoContent)
            .On("GET /v1/newsletters/info?jid=123%40newsletter", MetaJson)
            .On("GET /v1/newsletters/invite?code=INV", MetaJson)
            .On("POST /v1/newsletters/join", MetaJson)
            .On("POST /v1/newsletters/leave", status: HttpStatusCode.NoContent)
            .On("PUT /v1/newsletters/photo?jid=123%40newsletter", MetaJson)
            .On("DELETE /v1/newsletters/photo?jid=123%40newsletter", MetaJson)
            .On("GET /v1/newsletters/messages?jid=123%40newsletter&count=10&before=99", """
                [{"messageId":"M1","serverId":12,"timestamp":1700000000,"messageType":"text","isSender":true,"message":null,"reactions":[{"code":"👍","count":2}],"votes":[{"optionHash":"AQ==","count":1}],"forwardsCount":3,"viewsCount":20,"responsesCount":1,"originalTimestamp":null,"lastEditTimestampMs":null,"adminProfile":{"id":"A1","name":"Admin","pictureId":null,"pictureDirectPath":null}}]
                """)
            .On("GET /v1/newsletters/messages?jid=123%40newsletter&count=20", "[]")
            .On("GET /v1/newsletters/followers?jid=123%40newsletter&count=5", """
                [{"jid":"77@lid","phoneNumber":"15550100@s.whatsapp.net","displayName":"Ana","username":"ana","role":"subscriber","followTime":1700000000,"adminProfile":null}]
                """)
            .On("GET /v1/newsletters/admin?jid=123%40newsletter", """{"adminCount":2,"adminProfile":null,"adminProfilesEnabled":true}""")
            .On("GET /v1/newsletters/addons?jid=123%40newsletter&limit=5", """
                [{"serverId":12,"reaction":{"code":"❤️","timestamp":1700000001},"pollVote":{"optionHashes":["AQ=="],"timestamp":1700000002}}]
                """)
            .On("POST /v1/newsletters/owner", status: HttpStatusCode.NoContent)
            .On("POST /v1/newsletters/demote", status: HttpStatusCode.NoContent)
            .On("PUT /v1/newsletters/mute/admin", status: HttpStatusCode.NoContent)
            .On("PUT /v1/newsletters/mute/follower", status: HttpStatusCode.NoContent)
            .On("POST /v1/newsletters/live", """{"durationSeconds":300}""")
            .On("POST /v1/newsletters/polls", """{"id":"P1"}""")
            .On("POST /v1/newsletters/polls/vote", "\"ST1\"")
            .On("POST /v1/newsletters/reactions", "\"ST2\"")
            .On("PUT /v1/newsletters/messages", status: HttpStatusCode.NoContent)
            .On("DELETE /v1/newsletters/messages?jid=123%40newsletter&messageId=M1", status: HttpStatusCode.NoContent);

        Assert.Equal("News", Assert.Single(await _client.ListSubscribedNewslettersAsync(Ct)).Name);
        Assert.Equal(Channel, (await _client.CreateNewsletterAsync("News", "Daily", Ct)).Jid);
        Assert.Equal("News", (await _client.UpdateNewsletterAsync(Channel, "News", "Daily", Ct)).Name);
        await _client.DeleteNewsletterAsync(Channel, Ct);
        Assert.Equal("verified", (await _client.GetNewsletterMetadataAsync(Channel, Ct)).Verification);
        Assert.Equal("INV", (await _client.GetNewsletterMetadataByInviteAsync("INV", Ct)).InviteCode);
        Assert.Equal("owner", (await _client.JoinNewsletterAsync(Channel, Ct)).Role);
        await _client.LeaveNewsletterAsync(Channel, Ct);
        Assert.Equal(Channel, (await _client.SetNewsletterPictureAsync(Channel, [1, 2], Ct)).Jid);
        Assert.Equal(Channel, (await _client.RemoveNewsletterPictureAsync(Channel, Ct)).Jid);
        var msg = Assert.Single(await _client.GetNewsletterMessagesAsync(Channel, 10, 99, Ct));
        Assert.Equal((12UL, 2UL, "Admin"), (msg.ServerId, msg.Reactions[0].Count, msg.AdminProfile!.Name));
        Assert.Empty(await _client.GetNewsletterMessagesAsync(Channel, cancellationToken: Ct));
        Assert.Equal("Ana", Assert.Single(await _client.GetNewsletterFollowersAsync(Channel, 5, Ct)).DisplayName);
        Assert.Equal(2UL, (await _client.GetNewsletterAdminInfoAsync(Channel, Ct)).AdminCount);
        Assert.Equal(12UL, Assert.Single(await _client.GetNewsletterMyAddOnsAsync(Channel, 5, Ct)).ServerId);
        await _client.ChangeNewsletterOwnerAsync(Channel, Private, Ct);
        await _client.DemoteNewsletterAdminAsync(Channel, Private, Ct);
        await _client.SetNewsletterAdminMuteAsync(Channel, true, Ct);
        await _client.SetNewsletterFollowerMuteAsync(Channel, false, Ct);
        Assert.Equal(TimeSpan.FromSeconds(300), await _client.SubscribeNewsletterLiveUpdatesAsync(Channel, Ct));
        Assert.Equal("P1", await _client.SendNewsletterPollAsync(Channel, "Q?", ["A", "B"], 1, Ct));
        Assert.Equal("ST1", await _client.SendNewsletterPollVoteAsync(Channel, 12, ["A"], Ct));
        Assert.Equal("ST2", await _client.SendNewsletterReactionAsync(Channel, 12, "👍", Ct));
        await _client.EditNewsletterMessageAsync(Channel, "M1", new Message { Conversation = "edit" }, Ct);
        await _client.RevokeNewsletterMessageAsync(Channel, "M1", Ct);

        await Assert.ThrowsAsync<ArgumentException>(() => _client.UpdateNewsletterAsync(Channel, null, null, Ct));
        await Assert.ThrowsAsync<ArgumentOutOfRangeException>(() => _client.GetNewsletterMessagesAsync(Channel, 0, cancellationToken: Ct));
        await Assert.ThrowsAsync<ArgumentOutOfRangeException>(() => _client.GetNewsletterFollowersAsync(Channel, 0, Ct));
        await Assert.ThrowsAsync<ArgumentOutOfRangeException>(() => _client.GetNewsletterMyAddOnsAsync(Channel, 0, Ct));
        await Assert.ThrowsAsync<ArgumentOutOfRangeException>(() => _client.SendNewsletterPollVoteAsync(Channel, 0, ["A"], Ct));
        await Assert.ThrowsAsync<ArgumentOutOfRangeException>(() => _client.SendNewsletterReactionAsync(Channel, 0, "", Ct));
    }

    [Fact]
    public async Task CommunitiesCoverEveryOperation()
    {
        _bridge
            .On("GET /v1/communities", """[{"jid":"444@g.us","name":"Comm","participantCount":12}]""")
            .On("GET /v1/communities/metadata", $"{{\"444@g.us\":{GroupJson}}}")
            .On("POST /v1/communities", GroupJson)
            .On("DELETE /v1/communities?jid=444%40g.us", status: HttpStatusCode.NoContent)
            .On("GET /v1/communities/subgroups?jid=444%40g.us", """[{"jid":"555@g.us","name":"Gen","participantCount":5,"creation":1700000000,"owner":"77@lid","kind":"general","visibility":"visible"}]""")
            .On("GET /v1/communities/subgroups/counts?jid=444%40g.us", """{"555@g.us":5}""")
            .On("GET /v1/communities/subgroups/info?communityJid=444%40g.us&subgroupJid=555%40g.us", GroupJson)
            .On("POST /v1/communities/subgroups", GroupJson)
            .On("POST /v1/communities/subgroups/link", """{"succeeded":["555@g.us"],"failed":[{"jid":"666@g.us","error":403}]}""")
            .On("POST /v1/communities/subgroups/unlink", """{"succeeded":["555@g.us"],"failed":[]}""")
            .On("GET /v1/communities/participants?jid=444%40g.us", """[{"jid":"77@lid","phoneNumber":null,"isAdmin":true,"isSuperAdmin":false}]""")
            .On("POST /v1/communities/participants/remove", """[{"jid":"77@lid","phoneNumber":null,"error":0}]""");

        Assert.Equal("Comm", Assert.Single(await _client.ListCommunitiesAsync(Ct)).Name);
        Assert.Equal("Team", (await _client.GetCommunitiesMetadataAsync(Ct))[Team].Name);
        Assert.Equal(Team, (await _client.CreateCommunityAsync("Comm", "Desc", Ct)).Jid);
        await _client.DeactivateCommunityAsync(Team, Ct);
        Assert.Equal("general", Assert.Single(await _client.GetCommunitySubgroupsAsync(Team, Ct)).Kind);
        Assert.Equal(5u, (await _client.GetCommunitySubgroupCountsAsync(Team, Ct))[Sub]);
        Assert.Equal("Team", (await _client.QueryCommunitySubgroupAsync(Team, Sub, Ct)).Name);
        Assert.Equal(Team, (await _client.CreateCommunitySubgroupAsync(Team, "Sub", [Ana], true, Ct)).Jid);
        Assert.Equal(Team, (await _client.CreateCommunitySubgroupAsync(Team, "Sub", cancellationToken: Ct)).Jid);
        var linked = await _client.LinkCommunitySubgroupsAsync(Team, [Sub], Ct);
        Assert.Equal([Sub], linked.Succeeded);
        Assert.Equal([new SubgroupFailure("666@g.us", 403)], linked.Failed);
        Assert.Equal([Sub], (await _client.UnlinkCommunitySubgroupsAsync(Team, [Sub], true, Ct)).Succeeded);
        Assert.Equal(Private, Assert.Single(await _client.GetCommunityParticipantsAsync(Team, Ct)).Jid);
        Assert.Equal(0, Assert.Single(await _client.RemoveCommunityParticipantsAsync(Team, [Private], Ct)).Error);
    }

    [Fact]
    public async Task ExtendedGroupsCoverEveryOperation()
    {
        _bridge
            .On("PUT /v1/groups/settings?jid=444%40g.us", status: HttpStatusCode.NoContent)
            .On("POST /v1/groups/join-v4", """{"jid":"444@g.us","waitsApproval":false}""")
            .On("POST /v1/groups/requests/cancel?jid=444%40g.us", """[{"jid":"77@lid","phoneNumber":null,"error":0}]""")
            .On("POST /v1/groups/requests/revoke?jid=444%40g.us", """[{"jid":"77@lid","phoneNumber":null,"error":0}]""")
            .On("POST /v1/groups/photos", """[{"jid":"444@g.us","url":"https://img","directPath":"/p","photoId":"P1","status":200}]""")
            .On("POST /v1/groups/acknowledge", status: HttpStatusCode.NoContent)
            .On("POST /v1/groups/metadata/batch", $"[{{\"status\":\"found\",\"jid\":\"444@g.us\",\"group\":{GroupJson}}},{{\"status\":\"truncated\",\"jid\":\"555@g.us\",\"participantCount\":99}}]")
            .On("POST /v1/groups/overviews", """[{"status":"found","jid":"444@g.us","overview":{"jid":"444@g.us","name":"Team","participantCount":3,"isCommunity":false,"parentJid":null,"isAnnouncement":false,"isGeneral":false}}]""")
            .On("GET /v1/groups/routing?jid=444%40g.us", """{"participants":["77@lid"],"addressingMode":"lid","isCommunityAnnounce":false,"isLimitCompanionSharingEnabled":true}""")
            .On("GET /v1/groups/reports?jid=444%40g.us", """{"addressingMode":"lid","reports":[{"messageId":"M1","reporters":[{"jid":"77@lid","timestamp":1700000000,"phoneNumber":null,"username":"ana"}]}]}""")
            .On("POST /v1/groups/reports", status: HttpStatusCode.NoContent)
            .On("PUT /v1/groups/member-label", "\"ML1\"")
            .On("POST /v1/groups/participants/remove-linked?jid=444%40g.us", """[{"jid":"77@lid","phoneNumber":null,"error":0}]""")
            .On("POST /v1/groups/participants/with-history?jid=444%40g.us", """{"participants":[{"jid":"77@lid","phoneNumber":null,"error":0}],"historyShare":{"status":"shared","bundleMessageId":"B1","noticeMessageId":"N1","messageCount":2}}""")
            .On("POST /v1/groups/history/share?jid=444%40g.us", """{"status":"skipped","reason":"NoEligibleMessages"}""");

        await _client.ChangeGroupAsync(Team, new()
        {
            AllowAdminReports = true,
            GroupHistory = true,
            LimitSharing = false,
            MemberLinkMode = GroupMemberLinkMode.All,
            MemberShareHistoryMode = GroupMemberShareHistoryMode.Admin,
            NoFrequentlyForwarded = true
        }, Ct);
        Assert.Equal("all", _bridge.Json().GetProperty("memberLinkMode").GetString());
        Assert.Equal(new JoinedGroup(Team, false), await _client.JoinGroupV4Async(Team, "AbC", 4102444800, Private, Ct));
        Assert.Equal(0, Assert.Single(await _client.CancelMembershipRequestsAsync(Team, [Private], Ct)).Error);
        Assert.Equal(0, Assert.Single(await _client.RevokeMembershipRequestCodeAsync(Team, [Private], Ct)).Error);
        Assert.Equal("https://img", Assert.Single(await _client.GetGroupPicturesAsync([Team], true, Ct)).Url);
        await _client.AcknowledgeGroupAsync(Team, Ct);
        var batch = await _client.GetGroupsMetadataBatchAsync([Team, Sub], Ct);
        Assert.Equal((GroupLookupStatus.Found, GroupLookupStatus.Truncated, 99u), (batch[0].Status, batch[1].Status, batch[1].ParticipantCount));
        var overviews = await _client.GetGroupOverviewsAsync([Team], Ct);
        Assert.Equal("Team", Assert.Single(overviews).Overview!.Name);
        var routing = await _client.GetGroupRoutingInfoAsync(Team, Ct);
        Assert.Equal(("lid", true), (routing.AddressingMode, routing.IsLimitCompanionSharingEnabled));
        var reports = await _client.GetReportedGroupMessagesAsync(Team, Ct);
        Assert.Equal("M1", Assert.Single(reports.Reports).MessageId);
        await _client.ReportGroupMessagesAsync(Team, ["M1"], Ct);
        Assert.Equal("ML1", await _client.UpdateGroupMemberLabelAsync(Team, "Host", Ct));
        Assert.Equal(0, Assert.Single(await _client.RemoveParticipantsIncludingLinkedAsync(Team, [Private], Ct)).Error);
        var historyMsg = new WebMessageInfo { Key = new MessageKey { Id = "M1", RemoteJid = Team } };
        var added = await _client.AddParticipantsWithHistoryAsync(Team, [Private], [Private], [historyMsg], Ct);
        Assert.Equal(("shared", 2), (added.HistoryShare.Status, added.HistoryShare.MessageCount));
        var shared = await _client.ShareGroupHistoryWithMembersAsync(Team, [Private], [historyMsg], Ct);
        Assert.Equal(("skipped", "NoEligibleMessages"), (shared.Status, shared.Reason));
    }

    [Fact]
    public async Task ExtendedBusinessAssignmentsLabelsBotsAndUsernameWork()
    {
        _bridge
            .On("GET /v1/business/catalog?jid=77%40lid&after=c1&visitorToken=vt", """{"products":[],"after":null}""")
            .On("GET /v1/business/collections?jid=77%40lid&after=c1&visitorToken=vt", """{"collections":[{"id":"COL1","name":"Featured","products":[]}],"after":null}""")
            .On("GET /v1/business/collections?jid=77%40lid", """{"collections":[],"after":null}""")
            .On("GET /v1/business/order?jid=77%40lid&orderId=O1&token=T1", """{"products":[{"id":"P1","name":"Item","price":{"thousandths":5000,"currency":"USD"},"quantity":2,"images":[]}],"priceDetails":{"currency":"USD","subtotal":{"thousandths":10000,"currency":"USD"},"total":{"thousandths":10000,"currency":"USD"}},"creationTimestamp":1700000000}""")
            .On("PUT /v1/business/profile", status: HttpStatusCode.NoContent)
            .On("PUT /v1/business/cover-photo", status: HttpStatusCode.NoContent)
            .On("DELETE /v1/business/cover-photo?id=CP1", status: HttpStatusCode.NoContent)
            .On("GET /v1/business/assignments/readiness", """{"complete":true}""")
            .On("GET /v1/business/agents?onlyIfComplete=true", """{"complete":true,"agents":[{"id":"A1","name":"Agent","isDeleted":false}]}""")
            .On("GET /v1/business/agents?onlyIfComplete=false", """{"complete":true,"agents":[]}""")
            .On("GET /v1/business/assignments/chat?jid=15550100%40s.whatsapp.net&onlyIfComplete=false", """{"complete":true,"agent":{"id":"A1","name":"Agent","isDeleted":false}}""")
            .On("GET /v1/business/assignments/chat?jid=15550100%40s.whatsapp.net&onlyIfComplete=true", """{"complete":false,"agent":null}""")
            .On("GET /v1/business/assignments/agent?id=A1&onlyIfComplete=false", """{"complete":true,"chats":["15550100@s.whatsapp.net"]}""")
            .On("GET /v1/business/assignments/agent?id=A1&onlyIfComplete=true", """{"complete":false,"chats":[]}""")
            .On("PUT /v1/business/assignments", status: HttpStatusCode.NoContent)
            .On("DELETE /v1/business/assignments?jid=15550100%40s.whatsapp.net", status: HttpStatusCode.NoContent)
            .On("GET /v1/labels/all", """[{"id":"1","name":"VIP","color":2,"predefinedId":null,"orderIndex":0,"isActive":true,"listType":5,"isImmutable":false,"chats":["15550100@s.whatsapp.net"]}]""")
            .On("PUT /v1/labels/full", status: HttpStatusCode.NoContent)
            .On("POST /v1/labels/rebuild", """{"complete":true,"labels":3}""")
            .On("GET /v1/bots", """{"bhash":"H1","sections":[{"name":"Popular","bots":[{"jid":"1@bot","personaId":"P1"}]}]}""")
            .On("GET /v1/bots/hatch", """{"name":"Meta AI","profileThumb":"thumb"}""")
            .On("GET /v1/bots/hatch", "null")
            .On("GET /v1/account/username", """{"username":"alice","state":"ACTIVE","key":"k1"}""")
            .On("GET /v1/account/username", "null");

        Assert.Empty((await _client.GetCatalogAsync(Private, "c1", "vt", Ct)).Products);
        Assert.Equal("Featured", Assert.Single((await _client.GetBusinessCollectionsAsync(Private, "c1", "vt", Ct)).Collections).Name);
        Assert.Empty((await _client.GetBusinessCollectionsAsync(Private, cancellationToken: Ct)).Collections);
        var order = await _client.GetBusinessOrderAsync(Private, "O1", "T1", Ct);
        Assert.Equal((10m, "Item"), (order.PriceDetails!.Total!.Amount, order.Products[0].Name));
        await _client.UpdateBusinessProfileAsync(new() { Description = "Shop", Email = "a@b.test", Websites = ["https://a"], Categories = ["1"], Address = "Main", Latitude = 1.0, Longitude = 2.0 }, Ct);
        await _client.SetBusinessCoverPhotoAsync("CP1", "T1", 1700000000, Ct);
        await _client.RemoveBusinessCoverPhotoAsync("CP1", Ct);
        Assert.True((await _client.GetChatAssignmentsReadinessAsync(Ct)).Complete);
        Assert.Equal("A1", Assert.Single((await _client.GetBusinessAgentsAsync(true, Ct)).Agents).Id);
        Assert.Empty((await _client.GetBusinessAgentsAsync(false, Ct)).Agents);
        Assert.Equal("A1", (await _client.GetAssignedAgentAsync(Ana, false, Ct)).Agent!.Id);
        Assert.False((await _client.GetAssignedAgentAsync(Ana, true, Ct)).Complete);
        Assert.Equal([Ana], (await _client.GetAssignedChatsAsync("A1", false, Ct)).Chats);
        Assert.False((await _client.GetAssignedChatsAsync("A1", true, Ct)).Complete);
        await _client.AssignChatAsync(Ana, "A1", Ct);
        await _client.UnassignChatAsync(Ana, Ct);
        Assert.Equal("VIP", Assert.Single(await _client.GetAllLabelsAsync(Ct)).Name);
        await _client.WriteLabelAsync(new("1", "VIP", 2, null, 0, true, 5, false), Ct);
        Assert.Equal(new LabelsRebuildResult(true, 3), await _client.RebuildLabelsAsync(Ct));
        Assert.Equal("H1", (await _client.ListBotsAsync(Ct)).Bhash);
        Assert.Equal("Meta AI", (await _client.GetHatchBotProfileAsync(Ct))!.Name);
        Assert.Null(await _client.GetHatchBotProfileAsync(Ct));
        Assert.Equal("alice", (await _client.GetOwnUsernameAsync(Ct))!.Username);
        Assert.Null(await _client.GetOwnUsernameAsync(Ct));
    }

    [Fact]
    public async Task MessagingMediaDiagnosticsAndSessionControlsWork()
    {
        var key = new byte[32];
        var parent = new MessageReference(Team, "M1", false, Private);
        _bridge
            .On("POST /v1/media/upload?type=WhatsApp%20Document%20Keys", """{"url":"https://u","directPath":"/d","mediaKey":"AQ==","fileEncSha256":"Ag==","fileSha256":"Aw==","fileLength":3}""")
            .On("POST /v1/media/download-to-file", [7, 8, 9])
            .On("POST /v1/receipts/media-retry/many", """[{"chatJid":"444@g.us","id":"M1","directPath":"/new","error":null}]""")
            .On("POST /v1/messages/read", status: HttpStatusCode.NoContent)
            .On("POST /v1/messages/played", status: HttpStatusCode.NoContent)
            .On("POST /v1/history/request", status: HttpStatusCode.NoContent)
            .On("POST /v1/history/full-sync", """{"requestId":"REQ1"}""")
            .On("POST /v1/comments/text", """{"id":"CM1"}""")
            .On("POST /v1/comments/raw", """{"id":"CM2"}""")
            .On("POST /v1/events/create", """{"id":"EV1","creator":"77@lid","secret":"AQ=="}""")
            .On("POST /v1/events/respond", """{"id":"RV1"}""")
            .On("POST /v1/messages/edit-encrypted", """{"id":"ED1"}""")
            .On("POST /v1/messages/keep", """{"id":"KP1"}""")
            .On("POST /v1/link-preview/generate", """{"url":"https://ex.test","title":"Ex","description":"Desc","matchedText":"https://ex.test","jpegThumbnail":null,"hqThumbnail":{"directPath":"/hq","mediaKey":null,"fileSha256":null,"fileEncSha256":null,"width":100,"height":80}}""")
            .On("POST /v1/messages/text-with-preview", """{"id":"LP1"}""")
            .On("GET /v1/stickers/pack?packId=pk1&locale=pt", """{"id":"pk1","name":"Pack","publisher":"WA","description":null,"fileSize":"100","imageDataHash":null,"animated":true,"lottie":false,"trayImageId":"t1","stickers":[{"directPath":"/s","url":"https://s","mediaKey":"AQ==","fileSha256":"Ag==","fileEncSha256":"Aw==","fileSize":12,"mimetype":"image/webp","width":512,"height":512,"emojis":["😀"],"accessibilityText":"smile"}]}""")
            .On("POST /v1/reports/spam", """{"reportId":"R1"}""")
            .On("POST /v1/app-state/remove", status: HttpStatusCode.NoContent)
            .On("PUT /v1/privacy/disallowed", """{"dhash":"dh2"}""")
            .On("POST /v1/pair/cancel", status: HttpStatusCode.NoContent)
            .On("POST /v1/pair/passkey/confirm", status: HttpStatusCode.NoContent)
            .On("POST /v1/pair/passkey/respond", status: HttpStatusCode.NoContent)
            .On("GET /v1/diagnostics/memory", """{"totalEstimatedBytes":1024,"unboundedCounts":{"wasa_roots":1},"summary":"ok"}""")
            .On("GET /v1/diagnostics/stats", """{"bytesSent":10,"bytesReceived":20,"framesSent":1,"framesReceived":2,"messagesSent":3,"messagesReceived":4,"eventsDropped":0,"devicesUnkeyedTotal":0,"reconnects":1,"reconnectErrors":0,"resendsThrottled":0,"messagesSuppressedDuplicate":0,"lastDataReceivedMs":500}""")
            .On("GET /v1/session/reachability", """{"state":"reachable"}""")
            .On("POST /v1/session/pause", status: HttpStatusCode.NoContent)
            .On("POST /v1/session/resume", status: HttpStatusCode.NoContent)
            .On("POST /v1/session/reconnect", status: HttpStatusCode.NoContent)
            .On("PUT /v1/session/options", status: HttpStatusCode.NoContent);

        using var uploadStream = new MemoryStream([1, 2, 3]);
        Assert.Equal("/d", (await _client.UploadAsync(uploadStream, MediaKind.Document, Ct)).DirectPath);
        using var downloadStream = new MemoryStream();
        await _client.DownloadToAsync(new Message.Types.ImageMessage { DirectPath = "/d" }, downloadStream, Ct);
        Assert.Equal([7, 8, 9], downloadStream.ToArray());
        Assert.Equal("/new", Assert.Single(await _client.RequestMediaManyAsync([new(parent, key)], Ct)).DirectPath);

        await _client.MarkReadAsync(Team, ["M1"], Private, ReceiptVisibility.SelfOnly, Ct);
        Assert.Equal("selfOnly", _bridge.Json().GetProperty("visibility").GetString());
        await _client.MarkPlayedAsync(Team, ["M1"], Private, ReceiptVisibility.Visible, Ct);
        Assert.Equal("visible", _bridge.Json().GetProperty("visibility").GetString());
        await _client.RequestHistoryAsync(parent, DateTimeOffset.UnixEpoch, 10, "REQ0", Ct);
        Assert.Equal("REQ0", _bridge.Json().GetProperty("requestId").GetString());
        Assert.Equal("REQ1", (await _client.RequestFullHistorySyncAsync(1700000000, 30, "REQ1", Ct)).RequestId);

        Assert.Equal("CM1", await _client.SendCommentTextAsync(parent, "Hello", Ct));
        Assert.Equal("CM2", await _client.SendCommentAsync(parent, new Message { Conversation = "Hi" }, Ct));
        Assert.Equal("EV1", (await _client.CreateEventAsync(Team, "Standup", "Daily", 100, 200, "https://call", true, true, Ct)).Id);
        Assert.Equal("RV1", await _client.RespondToEventAsync(Team, "EV1", key, EventResponse.Going, Private, 1, Ct));
        Assert.Equal("ED1", await _client.EditEncryptedMessageAsync(Ana, "M1", key, new Message { Conversation = "Edited" }, Ct));
        Assert.Equal("KP1", await _client.KeepMessageAsync(parent, true, Ct));
        var preview = await _client.GenerateLinkPreviewAsync("https://ex.test", new(5, true, false), Ct);
        Assert.Equal(("Ex", 100u), (preview.Title, preview.HqThumbnail!.Width));
        Assert.Equal("Ex", (await _client.GenerateLinkPreviewAsync("https://ex.test", cancellationToken: Ct)).Title);
        Assert.Equal("LP1", await _client.SendTextWithLinkPreviewAsync(Ana, "Look https://ex.test", new(5, false, true), Ct));
        Assert.Equal("LP1", await _client.SendTextWithLinkPreviewAsync(Ana, "Look https://ex.test", cancellationToken: Ct));
        var pack = await _client.FetchStickerPackAsync("pk1", "pt", Ct);
        Assert.True(pack.Animated);
        Assert.Equal(512u, Assert.Single(pack.Stickers).Width);
        Assert.Equal("R1", (await _client.SendSpamReportAsync(new("M1", 1700000000, Ana, Private, Team, "Team", SpamFlow.GroupInfoReport, [1], "image", "chat"), Ct)).ReportId);
        await _client.RemoveAppStateAsync("regular_low", [new(["pin_v1", Ana], 5, [8, 1])], Ct);
        Assert.Equal("dh2", (await _client.SetPrivacyDisallowedListAsync("last", "dh1", [new(Ana, DisallowedListAction.Add, Ana)], Ct)).Dhash);

        await _client.CancelPairCodeAsync(Ct);
        await _client.SendPasskeyConfirmationAsync(Ct);
        await _client.SendPasskeyResponseAsync("{}", [1, 2, 3], Ct);
        Assert.Equal(1024UL, (await _client.GetMemoryReportAsync(Ct)).TotalEstimatedBytes);
        Assert.Equal(20UL, (await _client.GetStatsAsync(Ct)).BytesReceived);
        Assert.Equal(ReachabilityState.Reachable, await _client.GetReachabilityAsync(Ct));
        await _client.PauseAsync(Ct);
        await _client.ResumeAsync(Ct);
        await _client.ReconnectAsync(true, Ct);
        Assert.True(_bridge.Json().GetProperty("immediately").GetBoolean());
        await _client.SetSessionOptionsAsync(true, false, Ct);
    }

    [Fact]
    public async Task ExtendedVoipControlsAndSocketsWork()
    {
        _bridge
            .On("POST /v1/calls/group/accept-invite", status: HttpStatusCode.NoContent)
            .On("POST /v1/calls/group/preaccept-invite", status: HttpStatusCode.NoContent)
            .On("POST /v1/calls/waiting-room/admit", status: HttpStatusCode.NoContent)
            .On("POST /v1/calls/waiting-room/deny", status: HttpStatusCode.NoContent)
            .On("POST /v1/calls/waiting-room/heartbeat", status: HttpStatusCode.NoContent)
            .On("PUT /v1/calls/approval-required", status: HttpStatusCode.NoContent)
            .On("POST /v1/calls/muted", status: HttpStatusCode.NoContent)
            .On("POST /v1/calls/hand-raised", status: HttpStatusCode.NoContent)
            .On("POST /v1/calls/screen-share", status: HttpStatusCode.NoContent)
            .On("POST /v1/calls/terminate", status: HttpStatusCode.NoContent)
            .On("GET /v1/calls/link/preview?tokenOrUrl=abc&video=true", """{"token":"abc","video":true,"creator":"77@lid","creatorPhoneNumber":"15550100@s.whatsapp.net","waitingRoomEnabled":true,"isAdmin":false}""")
            .On("GET /v1/calls/link/preview?tokenOrUrl=abc&video=false", """{"token":"abc","video":false,"creator":"77@lid","creatorPhoneNumber":null,"waitingRoomEnabled":false,"isAdmin":true}""")
            .On("POST /v1/calls/link/join", """{"token":"abc","video":true,"callId":"C1","callCreator":"77@lid","waitingRoomEnabled":true,"inWaitingRoom":true,"isAdmin":false}""")
            .On("GET /v1/calls/lobby?callId=C1&callCreator=77%40lid", """{"callId":"C1","callCreator":"77@lid","groupJid":"444@g.us","transactionId":3,"media":"audio","connectedLimit":32,"joinable":true,"avUpgradable":false,"rekeyRequested":false,"participants":[{"jid":"77@lid","state":"connected","participantType":"creator","error":null,"devices":[{"jid":"77:1@lid","platform":"web","pid":1,"capabilityVersion":1}]}]}""")
            .On("GET /v1/calls/lobby?callId=C2&callCreator=77%40lid", "null");

        await _client.AcceptGroupCallInviteAsync("C1", Ct);
        await _client.PreacceptGroupCallInviteAsync("C1", Ct);
        await _client.AdmitWaitingRoomUserAsync("C1", Private, Ana, Ct);
        await _client.DenyWaitingRoomUserAsync("C1", Private, Ana, Ct);
        await _client.SendWaitingRoomHeartbeatAsync("C1", Private, Ct);
        await _client.SetCallApprovalRequiredAsync("C1", Private, true, Ct);
        await _client.AnnounceCallMutedAsync("C1", Ana, Private, true, Ct);
        await _client.SetCallHandRaisedAsync("C1", Private, true, Ct);
        await _client.SetCallScreenShareAsync("C1", Private, true, 7u, Ct);
        await _client.TerminateCallAsync("C1", Ana, Private, Ct);
        Assert.True((await _client.PreviewCallLinkAsync("abc", true, Ct)).WaitingRoomEnabled);
        Assert.True((await _client.PreviewCallLinkAsync("abc", false, Ct)).IsAdmin);
        Assert.True((await _client.JoinCallLinkAsync("abc", true, Ct)).InWaitingRoom);
        var lobby = await _client.QueryCallLobbyAsync("C1", Private, Ct);
        Assert.NotNull(lobby);
        Assert.Equal(("C1", Team, "audio", 3u, 32u, true, false, false),
            (lobby.CallId, lobby.GroupJid, lobby.Media, lobby.TransactionId, lobby.ConnectedLimit, lobby.Joinable, lobby.AvUpgradable, lobby.RekeyRequested));
        Assert.Single(lobby.Participants);
        Assert.Equal(("77@lid", "connected", "creator"), (lobby.Participants[0].Jid, lobby.Participants[0].State, lobby.Participants[0].ParticipantType));
        Assert.Equal(("77:1@lid", "web", 1u, 1u), (lobby.Participants[0].Devices[0].Jid, lobby.Participants[0].Devices[0].Platform, lobby.Participants[0].Devices[0].Pid, lobby.Participants[0].Devices[0].CapabilityVersion));
        Assert.Null(await _client.QueryCallLobbyAsync("C2", Private, Ct));

        // Exercise the WebSocket call endpoints against a minimal loopback HTTP responder.
        using var listener = new TcpListener(IPAddress.Loopback, 0);
        listener.Start();
        var port = ((IPEndPoint)listener.LocalEndpoint).Port;
        using var wsClient = new WhatsAppClient(new Uri($"http://127.0.0.1:{port}"), "token");
        var paths = new List<string>();
        var acceptLoop = Task.Run(async () =>
        {
            for (var i = 0; i < 10; i++)
            {
                using var tcp = await listener.AcceptTcpClientAsync(Ct);
                using var stream = tcp.GetStream();
                var buffer = new byte[1024];
                var read = await stream.ReadAsync(buffer, Ct);
                var firstLine = Encoding.ASCII.GetString(buffer, 0, read).Split("\r\n")[0];
                paths.Add(firstLine);
                await stream.WriteAsync("HTTP/1.1 409 Conflict\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"u8.ToArray(), Ct);
            }
        }, Ct);

        await Assert.ThrowsAsync<WhatsAppException>(() => wsClient.ConnectCallLinkAsync("tok", true, Ct));
        await Assert.ThrowsAsync<WhatsAppException>(() => wsClient.ConnectCallLinkAsync("tok", false, Ct));
        await Assert.ThrowsAsync<WhatsAppException>(() => wsClient.PlaceGroupCallAsync([Private, Ana], Team, true, Ct));
        await Assert.ThrowsAsync<WhatsAppException>(() => wsClient.PlaceGroupCallAsync([Private, Ana], cancellationToken: Ct));
        await Assert.ThrowsAsync<WhatsAppException>(() => wsClient.PlaceGroupBoundCallAsync(Team, false, Ct));
        await Assert.ThrowsAsync<WhatsAppException>(() => wsClient.PlaceGroupBoundCallAsync(Team, true, Ct));
        await Assert.ThrowsAsync<WhatsAppException>(() => wsClient.StartVoiceChatAsync(Team, cancellationToken: Ct));
        await Assert.ThrowsAsync<WhatsAppException>(() => wsClient.StartVoiceChatAsync(Team, [Private, Ana], Ct));
        await Assert.ThrowsAsync<WhatsAppException>(() => wsClient.JoinVoiceChatAsync("C1", Private, Team, Ct));
        await Assert.ThrowsAsync<WhatsAppException>(() => wsClient.JoinVoiceChatAsync("C1", Private, cancellationToken: Ct));
        await acceptLoop;
        Assert.Contains(paths, p => p.StartsWith("GET /v1/calls/call-link?tokenOrUrl=tok&video=true ", StringComparison.Ordinal));
        Assert.Contains(paths, p => p.StartsWith("GET /v1/calls/group?targets=77%40lid%2C15550100%40s.whatsapp.net&video=true&groupJid=444%40g.us ", StringComparison.Ordinal));
        Assert.Contains(paths, p => p.StartsWith("GET /v1/calls/group?targets=77%40lid%2C15550100%40s.whatsapp.net&video=false ", StringComparison.Ordinal));
        Assert.Contains(paths, p => p.StartsWith("GET /v1/calls/group-by-id?jid=444%40g.us&video=false ", StringComparison.Ordinal));
        Assert.Contains(paths, p => p.StartsWith("GET /v1/calls/voice-chat?jid=444%40g.us ", StringComparison.Ordinal));
        Assert.Contains(paths, p => p.StartsWith("GET /v1/calls/voice-chat?jid=444%40g.us&targets=77%40lid%2C15550100%40s.whatsapp.net ", StringComparison.Ordinal));
        Assert.Contains(paths, p => p.StartsWith("GET /v1/calls/voice-chat/join?callId=C1&callCreator=77%40lid&groupJid=444%40g.us ", StringComparison.Ordinal));
        Assert.Contains(paths, p => p.StartsWith("GET /v1/calls/voice-chat/join?callId=C1&callCreator=77%40lid ", StringComparison.Ordinal));
    }

    [Fact]
    public async Task MemoryResourcesAndHealthDiagnosticsWork()
    {
        const string memoryJson = """
            {
              "totalEstimatedBytes": 6144,
              "unboundedCounts": {"wasa_roots": 1, "presence_subscriptions": 3},
              "collections": {
                "signal_sessions": {"entries": 10, "bytes": 2048},
                "presence_subscriptions": {"entries": 3, "bytes": 512},
                "group_cache": {"entries": 2, "bytes": 512},
                "empty_cache": {"entries": 0, "bytes": 0}
              },
              "subsystems": [
                {"subsystem": "voip", "collection": "active_calls", "entries": 1, "bytes": 1024},
                {"subsystem": "voip", "collection": "idle_pool", "entries": 0, "bytes": 0}
              ],
              "byteCounters": {
                "inbound_chat_charged_bytes": 256,
                "inbound_ack_charged_bytes": 0,
                "history_sync_payload_bytes_peak": 99999
              },
              "counts": {"session_locks": 4, "chat_lanes": 2},
              "summary": "=== Memory Report ==="
            }
            """;
        const string resourcesJson = $$"""
            {
              "totalEstimatedBytes": 16384,
              "client": {{memoryJson}},
              "storage": {"memoryBytes": 8192, "totalBytes": 8192, "pages": 120, "freePages": 5, "walBytes": 4096, "ioReadBytes": 1000, "ioWriteBytes": 2000},
              "transport": {"readBufferBytes": 1024, "writeBufferBytes": 512, "tlsStateBytes": 512, "totalBytes": 2048},
              "http": {"poolConnections": 2, "poolBufferBytes": 1024, "inflightBytes": 256, "totalBytes": 1280},
              "summary": "=== Resource Report ==="
            }
            """;
        const string healthJson = $$"""
            {
              "isPaired": true,
              "isConnected": true,
              "isLoggedIn": true,
              "isReady": true,
              "reachability": "reachable",
              "stats": {"bytesSent":10,"bytesReceived":20,"framesSent":1,"framesReceived":2,"messagesSent":3,"messagesReceived":4,"eventsDropped":0,"devicesUnkeyedTotal":0,"reconnects":1,"reconnectErrors":0,"resendsThrottled":0,"messagesSuppressedDuplicate":0,"lastDataReceivedMs":500},
              "resources": {{resourcesJson}}
            }
            """;

        _bridge
            .On("GET /v1/diagnostics/memory", memoryJson)
            .On("GET /v1/diagnostics/resources", resourcesJson)
            .On("GET /v1/diagnostics/health", healthJson);

        var memory = await _client.GetMemoryReportAsync(Ct);
        Assert.Equal(6144UL, memory.TotalEstimatedBytes);
        Assert.Equal(new MemoryCollection(3UL, 512UL), memory.Collections["presence_subscriptions"]);
        Assert.Equal(4UL, memory.Counts["session_locks"]);
        Assert.Equal(99999UL, memory.ByteCounters["history_sync_payload_bytes_peak"]);

        var nonZero = memory.GetMemoryBreakdown();
        Assert.Equal(["signal_sessions", "voip.active_calls", "group_cache", "presence_subscriptions", "inbound_chat_charged_bytes"],
            nonZero.Select(x => x.Name).ToArray());
        Assert.Equal([2048UL, 1024UL, 512UL, 512UL, 256UL], nonZero.Select(x => x.Bytes).ToArray());
        Assert.Equal(10UL, nonZero[0].Entries);
        Assert.Null(nonZero[^1].Entries);

        var withZero = memory.GetMemoryBreakdown(includeZero: true);
        Assert.Equal(8, withZero.Count);
        Assert.DoesNotContain(withZero, x => x.Name == "history_sync_payload_bytes_peak");
        Assert.Contains(withZero, x => x.Name == "empty_cache" && x.Bytes == 0UL);
        Assert.Contains(withZero, x => x.Name == "voip.idle_pool" && x.Bytes == 0UL);
        Assert.Contains(withZero, x => x.Name == "inbound_ack_charged_bytes" && x.Bytes == 0UL);

        Assert.Equal(["signal_sessions", "voip.active_calls"], memory.GetTopConsumers(2).Select(x => x.Name).ToArray());
        Assert.Equal(5, memory.GetTopConsumers(10).Count);
        Assert.Throws<ArgumentOutOfRangeException>(() => memory.GetTopConsumers(0));
        Assert.Throws<ArgumentOutOfRangeException>(() => memory.GetTopConsumers(-1));

        var resources = await _client.GetResourceReportAsync(Ct);
        Assert.Equal(16384UL, resources.TotalEstimatedBytes);
        Assert.Equal((8192UL, 120UL, 5UL, 4096UL), (resources.Storage.TotalBytes, resources.Storage.Pages, resources.Storage.FreePages, resources.Storage.WalBytes));
        Assert.Equal(2048UL, resources.Transport!.TotalBytes);
        Assert.Equal(1280UL, resources.Http!.TotalBytes);

        var health = await _client.GetHealthAsync(Ct);
        Assert.True(health.IsPaired && health.IsConnected && health.IsLoggedIn && health.IsReady);
        Assert.Equal(ReachabilityState.Reachable, health.Reachability);
        Assert.Equal(20UL, health.Stats.BytesReceived);
        Assert.Equal(16384UL, health.Resources.TotalEstimatedBytes);

        var current = Process.GetCurrentProcess();
        var started = DateTimeOffset.UtcNow;
        var metrics = WhatsAppBridge.ReadProcessMetrics(current, current.Id, started);
        Assert.Equal(current.Id, metrics.ProcessId);
        Assert.True(metrics.WorkingSetBytes > 0);
        Assert.True(metrics.ThreadCount > 0);
        Assert.Equal(started, metrics.StartedAt);
    }
}
