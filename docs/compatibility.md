# What of whatsapp-rust is in .NET

<!-- Written by tools/upstream-api from upstream-api.tsv. -->

378 of the 378 methods and events an application can use are available, and 0 are not made yet. Another 119 are left out: they only make sense inside of the library.

## AppStateSettings (3/3)

| whatsapp-rust | .NET |
| --- | --- |
| `link_previews_disabled` | `GetLinkPreviewsDisabledAsync` |
| `set_keep_chats_archived` | `SetKeepChatsArchivedAsync` |
| `set_link_previews_disabled` | `SetLinkPreviewsDisabledAsync` |

## Blocking (4/4)

| whatsapp-rust | .NET |
| --- | --- |
| `block` | `SetBlockedAsync` |
| `get_blocklist` | `GetBlockedAsync` |
| `is_blocked` | `GetBlockedAsync` |
| `unblock` | `SetBlockedAsync` |

## Bots (2/2)

| whatsapp-rust | .NET |
| --- | --- |
| `hatch_profile` | `GetHatchBotProfileAsync` |
| `list` | `ListBotsAsync` |

## Business (7/7)

| whatsapp-rust | .NET |
| --- | --- |
| `get_catalog` | `GetCatalogAsync` |
| `get_collections` | `GetBusinessCollectionsAsync` |
| `get_order` | `GetBusinessOrderAsync` |
| `remove_cover_photo` | `RemoveBusinessCoverPhotoAsync` |
| `set_cover_photo` | `SetBusinessCoverPhotoAsync` |
| `update_profile` | `UpdateBusinessProfileAsync` |
| `with_catalog_visitor_token` | `GetCatalogAsync`, `GetBusinessCollectionsAsync` |

## ChatActions (21/21)

| whatsapp-rust | .NET |
| --- | --- |
| `archive_chat` | `SendAppStateAsync` |
| `clear_chat` | `ClearChatAsync` |
| `clear_chat_with_options` | `ClearChatAsync` |
| `delete_chat` | `DeleteChatAsync` |
| `delete_message_for_me` | `SendAppStateAsync` |
| `lock_chat` | `SetChatLockedAsync` |
| `mark_chat_as_read` | `SendAppStateAsync` |
| `mute_chat` | `SendAppStateAsync` |
| `mute_chat_until` | `SendAppStateAsync` |
| `pin_chat` | `SendAppStateAsync` |
| `pin_chat_with_range` | `SendAppStateAsync` |
| `remove_contact` | `RemoveContactAsync` |
| `save_contact` | `SaveContactAsync` |
| `set_favorites` | `SetFavoritesAsync` |
| `set_user_status_mute` | `SetStatusMutedAsync` |
| `star_message` | `SendAppStateAsync` |
| `unarchive_chat` | `SendAppStateAsync` |
| `unlock_chat` | `SetChatLockedAsync` |
| `unmute_chat` | `SendAppStateAsync` |
| `unpin_chat` | `SendAppStateAsync` |
| `unstar_message` | `SendAppStateAsync` |

## ChatAssignments (9/9)

| whatsapp-rust | .NET |
| --- | --- |
| `agents` | `GetBusinessAgentsAsync` |
| `agents_if_complete` | `GetBusinessAgentsAsync` |
| `assign_chat` | `AssignChatAsync` |
| `assigned_agent` | `GetAssignedAgentAsync` |
| `assigned_agent_if_complete` | `GetAssignedAgentAsync` |
| `assigned_chats` | `GetAssignedChatsAsync` |
| `assigned_chats_if_complete` | `GetAssignedChatsAsync` |
| `readiness` | `GetChatAssignmentsReadinessAsync` |
| `unassign_chat` | `UnassignChatAsync` |

## ChatThemes (3/3)

| whatsapp-rust | .NET |
| --- | --- |
| `clear` | `ClearThemeAsync` |
| `set` | `SetThemeAsync` |
| `set_custom_image` | `SetThemePictureAsync` |

## Chatstate (4/4)

| whatsapp-rust | .NET |
| --- | --- |
| `send` | `SetTypingAsync` |
| `send_composing` | `SetTypingAsync` |
| `send_paused` | `SetTypingAsync` |
| `send_recording` | `SetTypingAsync` |

## Client (74/74)

| whatsapp-rust | .NET |
| --- | --- |
| `cancel_pair_code` | `CancelPairCodeAsync` |
| `download` | `DownloadAsync` |
| `download_to_writer` | `DownloadToAsync` |
| `edit_message` | `EditTextAsync` |
| `edit_message_encrypted_raw` | `EditEncryptedMessageAsync` |
| `edit_message_raw` | `EditTextAsync` |
| `fetch_message_history` | `RequestHistoryAsync` |
| `fetch_message_history_with_id` | `RequestHistoryAsync` |
| `fetch_privacy_settings` | `GetPrivacyAsync` |
| `fetch_sticker_pack` | `FetchStickerPackAsync` |
| `forward_message` | `ForwardAsync` |
| `generate_link_preview` | `GenerateLinkPreviewAsync` |
| `generate_message_id` | `GenerateMessageIdAsync` |
| `get_business_profile` | `GetBusinessProfileAsync` |
| `get_lid_pn_entry` | `GetBlockedAsync` |
| `is_logged_in` | `GetStatusAsync` |
| `is_socket_connected` | `GetStatusAsync` |
| `keep_message` | `KeepMessageAsync` |
| `keep_message_raw` | `KeepMessageAsync` |
| `lid` | `GetProfileAsync` |
| `logout` | `LogoutAsync` |
| `mark_as_played` | `MarkPlayedAsync` |
| `mark_as_played_with_visibility` | `MarkPlayedAsync` |
| `mark_as_read` | `MarkReadAsync` |
| `mark_as_read_with_visibility` | `MarkReadAsync` |
| `mark_message_played` | `MarkPlayedAsync` |
| `mark_message_played_with_visibility` | `MarkPlayedAsync` |
| `mark_message_read` | `MarkReadAsync` |
| `mark_message_read_with_visibility` | `MarkReadAsync` |
| `memory_report` | `GetMemoryReportAsync` |
| `pair_with_code` | `PairWithPhoneAsync` |
| `pause` | `PauseAsync` |
| `pin_message` | `PinMessageAsync` |
| `pin_message_raw` | `PinMessageAsync` |
| `pn` | `GetProfileAsync` |
| `push_name` | `GetProfileAsync` |
| `reachability` | `GetReachabilityAsync` |
| `reconnect` | `ReconnectAsync` |
| `reconnect_immediately` | `ReconnectAsync` |
| `remove_app_state_action` | `RemoveAppStateAsync` |
| `request_full_history_sync` | `RequestFullHistorySyncAsync` |
| `request_full_history_sync_with_id` | `RequestFullHistorySyncAsync` |
| `request_syncd_snapshot_recovery` | `RecoverAppStateAsync` |
| `resume` | `ResumeAsync` |
| `resync_app_state` | `FetchAppStateAsync` |
| `resync_app_state_collection` | `FetchAppStateAsync` |
| `revoke_message` | `DeleteMessageAsync` |
| `revoke_message_raw` | `DeleteMessageAsync` |
| `run` | `ConnectAsync` |
| `send` | `SendAsync` |
| `send_app_state_action` | `SendAppStateAsync` |
| `send_message` | `SendAsync` |
| `send_passkey_confirmation` | `SendPasskeyConfirmationAsync` |
| `send_passkey_response` | `SendPasskeyResponseAsync` |
| `send_reaction` | `SendReactionAsync` |
| `send_reaction_raw` | `SendReactionAsync` |
| `send_spam_report` | `SendSpamReportAsync` |
| `send_text` | `SendTextAsync` |
| `send_text_with_link_preview` | `SendTextWithLinkPreviewAsync` |
| `set_chat_disappearing_timer` | `SetDisappearingAsync` |
| `set_default_disappearing_mode` | `SetDefaultDisappearingAsync` |
| `set_force_active_delivery_receipts` | `SetSessionOptionsAsync` |
| `set_privacy_disallowed_list` | `SetPrivacyDisallowedListAsync` |
| `set_privacy_setting` | `SetPrivacyAsync` |
| `set_skip_history_sync` | `SetSessionOptionsAsync` |
| `shutdown` | `DisposeAsync` |
| `stats` | `GetStatsAsync` |
| `subscribe` | `ListenAsync` |
| `subscribe_handler` | `ListenAsync` |
| `unpin_message` | `UnpinMessageAsync` |
| `unpin_message_raw` | `UnpinMessageAsync` |
| `upload` | `UploadAsync` |
| `upload_stream` | `UploadAsync` |
| `wait_for_session_ready` | `WaitUntilReadyAsync` |

Left out: `ab_prop_enabled`, `ab_prop_str`, `ab_props_fetch_enabled`, `acknowledge_stanza`, `acquire_decrypted_payload_forwarding`, `acquire_enc_decrypt_failed_forwarding`, `acquire_raw_node_forwarding`, `acquire_sent_frame_forwarding`, `add_lid_pn_mapping`, `add_lid_pn_mappings`, `add_stanza_interceptor`, `auto_reconnect_enabled`, `clean_dirty_bits`, `connect`, `device_memo_stats`, `ensure_pre_keys`, `ensure_primary_app_state_key`, `execute`, `execute_streaming`, `fetch_props`, `flush_pending_signal_state`, `generate_link_preview_with`, `has_enc_handler`, `http_client`, `identity_tags`, `is_lid_migrated`, `is_mobile_primary`, `is_paused`, `is_session_ready`, `is_socket_ready`, `mobile_primary`, `persistence_manager`, `plugin`, `plugin_event_router`, `plugin_manifests`, `plugin_stats`, `pq_signal_policy`, `presence_policy`, `primary_link_preview_support`, `process_sync_task`, `query_usync`, `refresh_media_conn`, `refresh_pre_keys`, `refresh_pre_keys_with_count`, `reject_stanza`, `replay_history_sync_notification`, `request_message_retry`, `resource_report`, `retransmit_message`, `retry_pdo_placeholder_resend_request`, `rotate_signed_pre_key`, `run_cache_maintenance`, `send_digest_key_bundle`, `send_history_sync_server_error_receipt`, `send_iq`, `send_iq_node`, `send_node`, `send_pdo_placeholder_resend_request`, `send_raw_bytes`, `set_ab_props_fetch`, `set_auto_reconnect`, `set_client_profile`, `set_device_props`, `set_group_notification_facts_provider`, `set_passive`, `set_passkey_authenticator`, `set_pq_signal_policy`, `set_presence_policy`, `set_relay_datagram_dialer`, `set_relay_transport_provider`, `set_resend_rate_limit`, `set_wanted_pre_key_count`, `shutdown_signal`, `signal_shutdown_sync`, `skip_history_sync_enabled`, `store_release`, `subscribe_chatstate_handler`, `typed_http_client`, `validate_digest_key`, `wait_for_node`, `wait_for_sent_node`, `wait_for_socket_ready`, `wait_for_startup_sync`, `wait_until_reachable`, `wanted_pre_key_count`.

## Comments (4/4)

| whatsapp-rust | .NET |
| --- | --- |
| `send_message` | `SendCommentAsync` |
| `send_message_raw` | `SendCommentAsync` |
| `send_text` | `SendCommentTextAsync` |
| `send_text_raw` | `SendCommentTextAsync` |

## Community (17/17)

| whatsapp-rust | .NET |
| --- | --- |
| `create` | `CreateCommunityAsync` |
| `create_subgroup` | `CreateCommunitySubgroupAsync` |
| `create_subgroup_with_options` | `CreateCommunitySubgroupAsync` |
| `deactivate` | `DeactivateCommunityAsync` |
| `fetch_participating_metadata` | `GetCommunitiesMetadataAsync` |
| `get_linked_groups_participants` | `GetCommunityParticipantsAsync` |
| `get_subgroup_participant_counts` | `GetCommunitySubgroupCountsAsync` |
| `get_subgroups` | `GetCommunitySubgroupsAsync` |
| `join_subgroup` | `JoinCommunitySubgroupAsync` |
| `join_subgroup_with_kind` | `JoinCommunitySubgroupAsync` |
| `leave` | `LeaveCommunityAsync` |
| `link_subgroups` | `LinkCommunitySubgroupsAsync` |
| `list_participating` | `ListCommunitiesAsync` |
| `query_linked_group` | `QueryCommunitySubgroupAsync` |
| `remove_participants` | `RemoveCommunityParticipantsAsync` |
| `set_allow_subgroup_suggestions` | `SetCommunitySubgroupSuggestionsAsync` |
| `unlink_subgroups` | `UnlinkCommunitySubgroupsAsync` |

## Contacts (3/3)

| whatsapp-rust | .NET |
| --- | --- |
| `find_by_username` | `FindByUsernameAsync` |
| `get_user_info` | `GetUsersAsync`, `GetAccountAsync` |
| `is_on_whatsapp` | `CheckPhonesAsync` |

## Event (84/84)

| whatsapp-rust | .NET |
| --- | --- |
| `AppStateSyncFailed` | `AppStateSyncError` |
| `ArchiveUpdate` | `Archive` |
| `BusinessStatusUpdate` | `BusinessName` |
| `CallEndedElsewhere` | `CallAccept`, `CallReject` |
| `CallLogHistory` | `CallLogHistory` |
| `CallLogSync` | `CallLogSync` |
| `ChatAssignmentUpdate` | `ChatAssignment` |
| `ChatPresence` | `ChatPresence` |
| `ChatThemeUpdate` | `Theme` |
| `ClearChatUpdate` | `ClearChat` |
| `ClientExpirationChanged` | `ClientExpiration` |
| `ClientOutdated` | `ClientOutdated` |
| `CompanionCodeRequest` | `CompanionCodeRequest` |
| `ConnectFailure` | `ConnectFailure` |
| `Connected` | `Connection` |
| `ContactNumberChanged` | `ContactNumberChanged` |
| `ContactRemoved` | `Contact` |
| `ContactSyncRequested` | `ContactSyncRequested` |
| `ContactUpdate` | `Contact` |
| `ContactUpdated` | `ContactUpdated` |
| `DeleteChatUpdate` | `DeleteChat` |
| `DeleteMessageForMeUpdate` | `DeleteForMe` |
| `DeviceAgentUpdate` | `DeviceAgent` |
| `DeviceListUpdate` | `DeviceList` |
| `DisableLinkPreviewsUpdate` | `LinkPreviews` |
| `DisappearingModeChanged` | `DisappearingMode` |
| `Disconnected` | `Connection` |
| `FavoriteStickerUpdate` | `FavoriteSticker` |
| `FavoritesUpdate` | `Favorites` |
| `FullHistorySyncOnDemandResponse` | `FullHistoryResponse` |
| `GroupUpdate` | `Group` |
| `HistorySync` | `HistorySync` |
| `IdentityChange` | `IdentityChange` |
| `IncomingCall` | `CallOffer`, `CallOfferNotice`, `CallAccept`, `CallReject`, `CallTerminate` |
| `LabelAssociationUpdate` | `Labeled` |
| `LabelEditUpdate` | `Label` |
| `LabelSublistUpdate` | `LabelSublist` |
| `LockChatUpdate` | `LockChat` |
| `LoggedOut` | `GetStatusAsync` |
| `MarkChatAsReadUpdate` | `MarkChatAsRead` |
| `MessageLabelAssociationUpdate` | `Labeled` |
| `Messages` | `Message` |
| `MissedCall` | `CallOffer`, `CallTerminate` |
| `MuteUpdate` | `Mute` |
| `NewsletterLiveUpdate` | `NewsletterLive` |
| `NoteEditUpdate` | `NoteEdit` |
| `OfflineSyncCompleted` | `OfflineSyncCompleted` |
| `OfflineSyncInterrupted` | `OfflineSyncInterrupted` |
| `OfflineSyncPreview` | `OfflineSyncPreview` |
| `OwnUsernameUpdate` | `OwnUsername` |
| `PairError` | `PairAsync` |
| `PairPasskeyConfirmation` | `PairPasskeyConfirmation` |
| `PairPasskeyError` | `PairPasskeyError` |
| `PairPasskeyRequest` | `PairPasskeyRequest` |
| `PairSuccess` | `PairAsync` |
| `PairingCode` | `PairWithPhoneAsync` |
| `PairingCodeError` | `PairWithPhoneAsync` |
| `PairingCodeRefresh` | `PairingCodeRefresh` |
| `PairingQrCode` | `PairAsync` |
| `PairingQrCodesExhausted` | `PairAsync` |
| `PictureUpdate` | `Picture` |
| `PinUpdate` | `Pin` |
| `Presence` | `Presence` |
| `QrScannedWithoutMultidevice` | `PairAsync` |
| `QuickReplyUpdate` | `QuickReply` |
| `ReachoutTimelockUpdate` | `Restriction` |
| `Receipt` | `Receipt` |
| `RemoveRecentStickerUpdate` | `ForgetSticker` |
| `RetiredPushNameUpdate` | `RetiredPushName` |
| `ScheduledMessagePosted` | `ScheduledPosted` |
| `ScheduledMessageRevealed` | `ScheduledRevealed` |
| `SelfPushNameUpdated` | `SelfPushName` |
| `ServerAck` | `SendAsync` |
| `StarUpdate` | `Star` |
| `StatusPrivacyUpdate` | `StatusPrivacy` |
| `StreamError` | `StreamError` |
| `StreamReplaced` | `Replaced` |
| `TemporaryBan` | `TemporaryBan` |
| `UnarchiveChatsSettingUpdate` | `KeepArchived` |
| `UndecryptableMessage` | `ViewOnce`, `Undecryptable` |
| `UserAboutUpdate` | `About` |
| `UserStatusMuteUpdate` | `StatusMute` |
| `UsernameDelete` | `UsernameDelete` |
| `UsernameSet` | `UsernameSet` |

Left out: `DecryptedPayload`, `DirtyState`, `EncDecryptFailed`, `MexNotification`, `Notification`, `RawNode`, `SentFrame`.

## Events (3/3)

| whatsapp-rust | .NET |
| --- | --- |
| `create` | `CreateEventAsync` |
| `respond` | `RespondToEventAsync` |
| `respond_raw` | `RespondToEventAsync` |

## Groups (45/45)

| whatsapp-rust | .NET |
| --- | --- |
| `acknowledge` | `AcknowledgeGroupAsync` |
| `add_participants` | `ChangeParticipantsAsync` |
| `add_participants_with_history` | `AddParticipantsWithHistoryAsync` |
| `approve_membership_requests` | `AnswerMembershipRequestsAsync` |
| `cancel_membership_requests` | `CancelMembershipRequestsAsync` |
| `create_group` | `CreateGroupAsync` |
| `demote_participants` | `ChangeParticipantsAsync` |
| `fetch_metadata` | `GetGroupAsync` |
| `fetch_metadata_batch` | `GetGroupsMetadataBatchAsync` |
| `fetch_overviews` | `GetGroupOverviewsAsync` |
| `get_invite_info` | `GetInvitedGroupAsync` |
| `get_invite_link` | `GetInviteLinkAsync`, `ResetInviteLinkAsync` |
| `get_membership_requests` | `GetMembershipRequestsAsync` |
| `get_profile_pictures` | `GetGroupPicturesAsync` |
| `get_reported_messages` | `GetReportedGroupMessagesAsync` |
| `join_with_invite_code` | `JoinGroupAsync` |
| `join_with_invite_v4` | `JoinGroupV4Async` |
| `leave` | `LeaveGroupAsync` |
| `list_participating` | `GetGroupsAsync` |
| `promote_participants` | `ChangeParticipantsAsync` |
| `reject_membership_requests` | `AnswerMembershipRequestsAsync` |
| `remove_participants` | `ChangeParticipantsAsync` |
| `remove_participants_including_linked_groups` | `RemoveParticipantsIncludingLinkedAsync` |
| `remove_profile_picture` | `RemoveGroupPictureAsync` |
| `report_messages_to_admins` | `ReportGroupMessagesAsync` |
| `resolve_participant_addresses` | `GetGroupAsync` |
| `revoke_request_code` | `RevokeMembershipRequestCodeAsync` |
| `routing_info` | `GetGroupRoutingInfoAsync` |
| `set_allow_admin_reports` | `ChangeGroupAsync` |
| `set_announce` | `ChangeGroupAsync` |
| `set_description` | `ChangeGroupAsync` |
| `set_ephemeral` | `ChangeGroupAsync` |
| `set_group_history` | `ChangeGroupAsync` |
| `set_limit_sharing` | `ChangeGroupAsync` |
| `set_locked` | `ChangeGroupAsync` |
| `set_member_add_mode` | `ChangeGroupAsync` |
| `set_member_link_mode` | `ChangeGroupAsync` |
| `set_member_share_history_mode` | `ChangeGroupAsync` |
| `set_membership_approval` | `ChangeGroupAsync` |
| `set_no_frequently_forwarded` | `ChangeGroupAsync` |
| `set_profile_picture` | `SetGroupPictureAsync` |
| `set_subject` | `ChangeGroupAsync` |
| `share_group_history_with_members` | `ShareGroupHistoryWithMembersAsync` |
| `update_member_label` | `UpdateGroupMemberLabelAsync` |
| `update_member_label_with_id` | `UpdateGroupMemberLabelAsync` |

Left out: `deliver_prepared_history_share`, `prepare_group_history_share`, `prepare_group_history_share_to_members`, `retry_group_history`.

## Labels (10/10)

| whatsapp-rust | .NET |
| --- | --- |
| `add_chat_label` | `SetLabelAsync` |
| `add_message_label` | `SetLabelAsync` |
| `create_label` | `SaveLabelAsync` |
| `delete_label` | `DeleteLabelAsync` |
| `rebuild` | `RebuildLabelsAsync` |
| `remove_chat_label` | `SetLabelAsync` |
| `remove_message_label` | `SetLabelAsync` |
| `view` | `GetLabelsAsync` |
| `view_all` | `GetAllLabelsAsync` |
| `write_label` | `WriteLabelAsync` |

Left out: `guard`.

## MediaReupload (2/2)

| whatsapp-rust | .NET |
| --- | --- |
| `request` | `RequestMediaAsync` |
| `request_many` | `RequestMediaManyAsync` |

## Mex (3/3)

| whatsapp-rust | .NET |
| --- | --- |
| `fetch_new_chat_message_capping_info` | `GetNewChatLimitAsync` |
| `fetch_reachout_timelock` | `GetRestrictionAsync` |
| `get_username` | `GetOwnUsernameAsync` |

Left out: `execute`.

## Newsletter (30/30)

| whatsapp-rust | .NET |
| --- | --- |
| `change_owner` | `ChangeNewsletterOwnerAsync` |
| `create` | `CreateNewsletterAsync` |
| `delete` | `DeleteNewsletterAsync` |
| `demote_admin` | `DemoteNewsletterAdminAsync` |
| `edit_message` | `EditNewsletterMessageAsync` |
| `edit_message_raw` | `EditNewsletterMessageAsync` |
| `get_admin_capabilities` | `GetNewsletterAdminCapabilitiesAsync` |
| `get_admin_info` | `GetNewsletterAdminInfoAsync` |
| `get_followers` | `GetNewsletterFollowersAsync` |
| `get_messages` | `GetNewsletterMessagesAsync` |
| `get_metadata` | `GetNewsletterMetadataAsync` |
| `get_metadata_by_invite` | `GetNewsletterMetadataByInviteAsync` |
| `get_my_addons` | `GetNewsletterMyAddOnsAsync` |
| `join` | `JoinNewsletterAsync` |
| `leave` | `LeaveNewsletterAsync` |
| `list_admin_capabilities` | `ListNewsletterAdminCapabilitiesAsync` |
| `list_subscribed` | `ListSubscribedNewslettersAsync` |
| `remove_picture` | `RemoveNewsletterPictureAsync` |
| `revoke_message` | `RevokeNewsletterMessageAsync` |
| `revoke_message_raw` | `RevokeNewsletterMessageAsync` |
| `send_poll` | `SendNewsletterPollAsync` |
| `send_poll_vote` | `SendNewsletterPollVoteAsync` |
| `send_poll_vote_raw` | `SendNewsletterPollVoteAsync` |
| `send_reaction` | `SendNewsletterReactionAsync` |
| `send_reaction_raw` | `SendNewsletterReactionAsync` |
| `set_admin_mute` | `SetNewsletterAdminMuteAsync` |
| `set_follower_mute` | `SetNewsletterFollowerMuteAsync` |
| `set_picture` | `SetNewsletterPictureAsync` |
| `subscribe_live_updates` | `SubscribeNewsletterLiveUpdatesAsync` |
| `update` | `UpdateNewsletterAsync` |

## Pictures (1/1)

| whatsapp-rust | .NET |
| --- | --- |
| `lookup` | `GetPictureAsync` |

## Polls (7/7)

| whatsapp-rust | .NET |
| --- | --- |
| `aggregate_votes` | `AggregateVotesAsync` |
| `create` | `CreatePollAsync` |
| `create_quiz` | `CreateQuizAsync` |
| `decrypt_vote` | `OpenVoteAsync` |
| `decrypt_vote_raw` | `OpenVoteAsync` |
| `vote` | `VotePollAsync` |
| `vote_raw` | `VotePollAsync` |

## Presence (5/5)

| whatsapp-rust | .NET |
| --- | --- |
| `set` | `SetPresenceAsync` |
| `set_available` | `SetPresenceAsync` |
| `set_unavailable` | `SetPresenceAsync` |
| `subscribe` | `SubscribePresenceAsync` |
| `unsubscribe` | `UnsubscribePresenceAsync` |

## Profile (7/7)

| whatsapp-rust | .NET |
| --- | --- |
| `clear_text_status` | `ClearTextStatusAsync` |
| `remove_profile_picture` | `RemoveProfilePictureAsync` |
| `set_profile_picture` | `SetProfilePictureAsync` |
| `set_push_name` | `SetNameAsync` |
| `set_status_text` | `SetAboutAsync` |
| `set_text_status` | `SetTextStatusAsync` |
| `sync_push_name` | `SetNameAsync` |

## QuickReplies (2/2)

| whatsapp-rust | .NET |
| --- | --- |
| `delete_quick_reply` | `DeleteQuickReplyAsync` |
| `set_quick_reply` | `SaveQuickReplyAsync` |

## Scheduled (2/2)

| whatsapp-rust | .NET |
| --- | --- |
| `prepare` | `ScheduleAsync` |
| `unschedule` | `CancelScheduledAsync` |

## Signal (0/0)

Left out: `assert_sessions`, `create_participant_nodes`, `decrypt_group_message`, `decrypt_message`, `delete_sender_key`, `delete_sessions`, `encrypt_group_message`, `encrypt_message`, `get_user_devices`, `has_sender_key`, `install_prekey_bundle`, `migrate_sessions`, `process_sender_key_distribution`, `security_code`, `sender_key_distribution`, `session_info`, `validate_session`.

## Status (6/6)

| whatsapp-rust | .NET |
| --- | --- |
| `audience` | `GetStatusAudienceAsync` |
| `revoke` | `DeleteMessageAsync` |
| `send_image` | `SendImageAsync` |
| `send_raw` | `SendAsync` |
| `send_text` | `SendTextAsync` |
| `send_video` | `SendVideoAsync` |

## TcToken (0/0)

Left out: `get`, `get_all_jids`, `issue_tokens`, `prune_expired`.

## Voip (20/20)

| whatsapp-rust | .NET |
| --- | --- |
| `accept` | `AnswerCallAsync` |
| `accept_group_invite` | `AcceptGroupCallInviteAsync` |
| `admit_waiting_user` | `AdmitWaitingRoomUserAsync` |
| `announce_muted` | `AnnounceCallMutedAsync` |
| `call` | `PlaceCallAsync` |
| `call_link` | `ConnectCallLinkAsync` |
| `create_call_link` | `CreateCallLinkAsync` |
| `deny_waiting_user` | `DenyWaitingRoomUserAsync` |
| `group_call` | `PlaceGroupCallAsync` |
| `group_call_by_id` | `PlaceGroupBoundCallAsync` |
| `join_call_link` | `JoinCallLinkAsync` |
| `preaccept_group_invite` | `PreacceptGroupCallInviteAsync` |
| `preview_call_link` | `PreviewCallLinkAsync` |
| `reject` | `RejectCallAsync` |
| `reject_call` | `RejectCallAsync` |
| `set_approval_required` | `SetCallApprovalRequiredAsync` |
| `set_hand_raised` | `SetCallHandRaisedAsync` |
| `set_screen_share` | `SetCallScreenShareAsync` |
| `terminate` | `TerminateCallAsync` |
| `waiting_room_heartbeat` | `SendWaitingRoomHeartbeatAsync` |
