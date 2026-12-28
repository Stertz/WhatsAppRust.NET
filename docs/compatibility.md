# What of whatsapp-rust is in .NET

<!-- Written by tools/upstream-api from upstream-api.tsv. -->

210 of the 383 methods and events an application can use are available, and 173 are not made yet. Another 114 are left out: they only make sense inside of the library.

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

## Bots (0/2)

Not yet: `hatch_profile`, `list`.

## Business (1/7)

| whatsapp-rust | .NET |
| --- | --- |
| `get_catalog` | `GetCatalogAsync` |

Not yet: `get_collections`, `get_order`, `remove_cover_photo`, `set_cover_photo`, `update_profile`, `with_catalog_visitor_token`.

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

## ChatAssignments (0/9)

Not yet: `agents`, `agents_if_complete`, `assign_chat`, `assigned_agent`, `assigned_agent_if_complete`, `assigned_chats`, `assigned_chats_if_complete`, `readiness`, `unassign_chat`.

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

## Client (44/74)

| whatsapp-rust | .NET |
| --- | --- |
| `download` | `DownloadAsync` |
| `edit_message` | `EditTextAsync` |
| `edit_message_raw` | `EditTextAsync` |
| `fetch_message_history` | `RequestHistoryAsync` |
| `fetch_privacy_settings` | `GetPrivacyAsync` |
| `forward_message` | `ForwardAsync` |
| `generate_message_id` | `GenerateMessageIdAsync` |
| `get_business_profile` | `GetBusinessProfileAsync` |
| `get_lid_pn_entry` | `GetBlockedAsync` |
| `is_logged_in` | `GetStatusAsync` |
| `is_socket_connected` | `GetStatusAsync` |
| `lid` | `GetProfileAsync` |
| `logout` | `LogoutAsync` |
| `mark_as_played` | `MarkPlayedAsync` |
| `mark_as_read` | `MarkReadAsync` |
| `mark_message_played` | `MarkPlayedAsync` |
| `mark_message_read` | `MarkReadAsync` |
| `pair_with_code` | `PairWithPhoneAsync` |
| `pin_message` | `PinMessageAsync` |
| `pin_message_raw` | `PinMessageAsync` |
| `pn` | `GetProfileAsync` |
| `push_name` | `GetProfileAsync` |
| `request_syncd_snapshot_recovery` | `RecoverAppStateAsync` |
| `resync_app_state` | `FetchAppStateAsync` |
| `resync_app_state_collection` | `FetchAppStateAsync` |
| `revoke_message` | `DeleteMessageAsync` |
| `revoke_message_raw` | `DeleteMessageAsync` |
| `run` | `ConnectAsync` |
| `send` | `SendAsync` |
| `send_app_state_action` | `SendAppStateAsync` |
| `send_message` | `SendAsync` |
| `send_reaction` | `SendReactionAsync` |
| `send_reaction_raw` | `SendReactionAsync` |
| `send_text` | `SendTextAsync` |
| `set_chat_disappearing_timer` | `SetDisappearingAsync` |
| `set_default_disappearing_mode` | `SetDefaultDisappearingAsync` |
| `set_privacy_setting` | `SetPrivacyAsync` |
| `shutdown` | `DisposeAsync` |
| `subscribe` | `ListenAsync` |
| `subscribe_handler` | `ListenAsync` |
| `unpin_message` | `UnpinMessageAsync` |
| `unpin_message_raw` | `UnpinMessageAsync` |
| `upload` | `UploadAsync` |
| `wait_for_session_ready` | `WaitUntilReadyAsync` |

Not yet: `cancel_pair_code`, `download_to_writer`, `edit_message_encrypted_raw`, `fetch_message_history_with_id`, `fetch_sticker_pack`, `generate_link_preview`, `keep_message`, `keep_message_raw`, `mark_as_played_with_visibility`, `mark_as_read_with_visibility`, `mark_message_played_with_visibility`, `mark_message_read_with_visibility`, `memory_report`, `pause`, `reachability`, `reconnect`, `reconnect_immediately`, `remove_app_state_action`, `request_full_history_sync`, `request_full_history_sync_with_id`, `resume`, `send_passkey_confirmation`, `send_passkey_response`, `send_spam_report`, `send_text_with_link_preview`, `set_force_active_delivery_receipts`, `set_privacy_disallowed_list`, `set_skip_history_sync`, `stats`, `upload_stream`.

Left out: `ab_prop_enabled`, `ab_prop_str`, `ab_props_fetch_enabled`, `acknowledge_stanza`, `acquire_decrypted_payload_forwarding`, `acquire_enc_decrypt_failed_forwarding`, `acquire_raw_node_forwarding`, `acquire_sent_frame_forwarding`, `add_lid_pn_mapping`, `add_lid_pn_mappings`, `add_stanza_interceptor`, `auto_reconnect_enabled`, `clean_dirty_bits`, `connect`, `device_memo_stats`, `ensure_pre_keys`, `ensure_primary_app_state_key`, `execute`, `execute_streaming`, `fetch_props`, `flush_pending_signal_state`, `generate_link_preview_with`, `has_enc_handler`, `http_client`, `identity_tags`, `is_lid_migrated`, `is_mobile_primary`, `is_paused`, `is_session_ready`, `is_socket_ready`, `mobile_primary`, `persistence_manager`, `plugin`, `plugin_event_router`, `plugin_manifests`, `plugin_stats`, `pq_signal_policy`, `presence_policy`, `primary_link_preview_support`, `process_sync_task`, `query_usync`, `refresh_media_conn`, `refresh_pre_keys`, `refresh_pre_keys_with_count`, `reject_stanza`, `replay_history_sync_notification`, `request_message_retry`, `resource_report`, `retransmit_message`, `retry_pdo_placeholder_resend_request`, `rotate_signed_pre_key`, `run_cache_maintenance`, `send_digest_key_bundle`, `send_history_sync_server_error_receipt`, `send_iq`, `send_iq_node`, `send_node`, `send_pdo_placeholder_resend_request`, `send_raw_bytes`, `set_ab_props_fetch`, `set_auto_reconnect`, `set_client_profile`, `set_device_props`, `set_group_notification_facts_provider`, `set_passive`, `set_passkey_authenticator`, `set_pq_signal_policy`, `set_presence_policy`, `set_relay_datagram_dialer`, `set_relay_transport_provider`, `set_resend_rate_limit`, `set_wanted_pre_key_count`, `shutdown_signal`, `signal_shutdown_sync`, `skip_history_sync_enabled`, `store_release`, `subscribe_chatstate_handler`, `typed_http_client`, `validate_digest_key`, `wait_for_node`, `wait_for_sent_node`, `wait_for_socket_ready`, `wait_for_startup_sync`, `wait_until_reachable`, `wanted_pre_key_count`.

## Comments (0/4)

Not yet: `send_message`, `send_message_raw`, `send_text`, `send_text_raw`.

## Community (4/17)

| whatsapp-rust | .NET |
| --- | --- |
| `join_subgroup` | `JoinCommunitySubgroupAsync` |
| `join_subgroup_with_kind` | `JoinCommunitySubgroupAsync` |
| `leave` | `LeaveCommunityAsync` |
| `set_allow_subgroup_suggestions` | `SetCommunitySubgroupSuggestionsAsync` |

Not yet: `create`, `create_subgroup`, `create_subgroup_with_options`, `deactivate`, `fetch_participating_metadata`, `get_linked_groups_participants`, `get_subgroup_participant_counts`, `get_subgroups`, `link_subgroups`, `list_participating`, `query_linked_group`, `remove_participants`, `unlink_subgroups`.

## Contacts (3/3)

| whatsapp-rust | .NET |
| --- | --- |
| `find_by_username` | `FindByUsernameAsync` |
| `get_user_info` | `GetUsersAsync`, `GetAccountAsync` |
| `is_on_whatsapp` | `CheckPhonesAsync` |

## Event (52/84)

| whatsapp-rust | .NET |
| --- | --- |
| `AppStateSyncFailed` | `AppStateSyncError` |
| `ArchiveUpdate` | `Archive` |
| `BusinessStatusUpdate` | `BusinessName` |
| `CallEndedElsewhere` | `CallAccept`, `CallReject` |
| `ChatPresence` | `ChatPresence` |
| `ChatThemeUpdate` | `Theme` |
| `ClearChatUpdate` | `ClearChat` |
| `Connected` | `Connection` |
| `ContactRemoved` | `Contact` |
| `ContactUpdate` | `Contact` |
| `DeleteChatUpdate` | `DeleteChat` |
| `DeleteMessageForMeUpdate` | `DeleteForMe` |
| `DisableLinkPreviewsUpdate` | `LinkPreviews` |
| `Disconnected` | `Connection` |
| `FavoriteStickerUpdate` | `FavoriteSticker` |
| `FavoritesUpdate` | `Favorites` |
| `GroupUpdate` | `Group` |
| `HistorySync` | `HistorySync` |
| `IncomingCall` | `CallOffer`, `CallOfferNotice`, `CallAccept`, `CallReject`, `CallTerminate` |
| `LabelAssociationUpdate` | `Labeled` |
| `LabelEditUpdate` | `Label` |
| `LockChatUpdate` | `LockChat` |
| `LoggedOut` | `GetStatusAsync` |
| `MarkChatAsReadUpdate` | `MarkChatAsRead` |
| `MessageLabelAssociationUpdate` | `Labeled` |
| `Messages` | `Message` |
| `MissedCall` | `CallOffer`, `CallTerminate` |
| `MuteUpdate` | `Mute` |
| `PairError` | `PairAsync` |
| `PairSuccess` | `PairAsync` |
| `PairingCode` | `PairWithPhoneAsync` |
| `PairingCodeError` | `PairWithPhoneAsync` |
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
| `ScheduledMessagePosted` | `ScheduledPosted` |
| `ScheduledMessageRevealed` | `ScheduledRevealed` |
| `ServerAck` | `SendAsync` |
| `StarUpdate` | `Star` |
| `StreamReplaced` | `Replaced` |
| `TemporaryBan` | `TemporaryBan` |
| `UnarchiveChatsSettingUpdate` | `KeepArchived` |
| `UndecryptableMessage` | `ViewOnce` |
| `UserAboutUpdate` | `About` |
| `UserStatusMuteUpdate` | `StatusMute` |

Not yet: `CallLogHistory`, `CallLogSync`, `ChatAssignmentUpdate`, `ClientExpirationChanged`, `ClientOutdated`, `CompanionCodeRequest`, `ConnectFailure`, `ContactNumberChanged`, `ContactSyncRequested`, `ContactUpdated`, `DeviceAgentUpdate`, `DeviceListUpdate`, `DisappearingModeChanged`, `FullHistorySyncOnDemandResponse`, `IdentityChange`, `LabelSublistUpdate`, `NewsletterLiveUpdate`, `NoteEditUpdate`, `OfflineSyncCompleted`, `OfflineSyncInterrupted`, `OfflineSyncPreview`, `OwnUsernameUpdate`, `PairPasskeyConfirmation`, `PairPasskeyError`, `PairPasskeyRequest`, `PairingCodeRefresh`, `RetiredPushNameUpdate`, `SelfPushNameUpdated`, `StatusPrivacyUpdate`, `StreamError`, `UsernameDelete`, `UsernameSet`.

Left out: `DecryptedPayload`, `DirtyState`, `EncDecryptFailed`, `MexNotification`, `Notification`, `RawNode`, `SentFrame`.

## Events (0/3)

Not yet: `create`, `respond`, `respond_raw`.

## Groups (24/49)

| whatsapp-rust | .NET |
| --- | --- |
| `add_participants` | `ChangeParticipantsAsync` |
| `approve_membership_requests` | `AnswerMembershipRequestsAsync` |
| `create_group` | `CreateGroupAsync` |
| `demote_participants` | `ChangeParticipantsAsync` |
| `fetch_metadata` | `GetGroupAsync` |
| `get_invite_info` | `GetInvitedGroupAsync` |
| `get_invite_link` | `GetInviteLinkAsync`, `ResetInviteLinkAsync` |
| `get_membership_requests` | `GetMembershipRequestsAsync` |
| `join_with_invite_code` | `JoinGroupAsync` |
| `leave` | `LeaveGroupAsync` |
| `list_participating` | `GetGroupsAsync` |
| `promote_participants` | `ChangeParticipantsAsync` |
| `reject_membership_requests` | `AnswerMembershipRequestsAsync` |
| `remove_participants` | `ChangeParticipantsAsync` |
| `remove_profile_picture` | `RemoveGroupPictureAsync` |
| `resolve_participant_addresses` | `GetGroupAsync` |
| `set_announce` | `ChangeGroupAsync` |
| `set_description` | `ChangeGroupAsync` |
| `set_ephemeral` | `ChangeGroupAsync` |
| `set_locked` | `ChangeGroupAsync` |
| `set_member_add_mode` | `ChangeGroupAsync` |
| `set_membership_approval` | `ChangeGroupAsync` |
| `set_profile_picture` | `SetGroupPictureAsync` |
| `set_subject` | `ChangeGroupAsync` |

Not yet: `acknowledge`, `add_participants_with_history`, `cancel_membership_requests`, `deliver_prepared_history_share`, `fetch_metadata_batch`, `fetch_overviews`, `get_profile_pictures`, `get_reported_messages`, `join_with_invite_v4`, `prepare_group_history_share`, `prepare_group_history_share_to_members`, `remove_participants_including_linked_groups`, `report_messages_to_admins`, `retry_group_history`, `revoke_request_code`, `routing_info`, `set_allow_admin_reports`, `set_group_history`, `set_limit_sharing`, `set_member_link_mode`, `set_member_share_history_mode`, `set_no_frequently_forwarded`, `share_group_history_with_members`, `update_member_label`, `update_member_label_with_id`.

## Labels (7/11)

| whatsapp-rust | .NET |
| --- | --- |
| `add_chat_label` | `SetLabelAsync` |
| `add_message_label` | `SetLabelAsync` |
| `create_label` | `SaveLabelAsync` |
| `delete_label` | `DeleteLabelAsync` |
| `remove_chat_label` | `SetLabelAsync` |
| `remove_message_label` | `SetLabelAsync` |
| `view` | `GetLabelsAsync` |

Not yet: `guard`, `rebuild`, `view_all`, `write_label`.

## MediaReupload (1/2)

| whatsapp-rust | .NET |
| --- | --- |
| `request` | `RequestMediaAsync` |

Not yet: `request_many`.

## Mex (2/3)

| whatsapp-rust | .NET |
| --- | --- |
| `fetch_new_chat_message_capping_info` | `GetNewChatLimitAsync` |
| `fetch_reachout_timelock` | `GetRestrictionAsync` |

Not yet: `get_username`.

Left out: `execute`.

## Newsletter (2/30)

| whatsapp-rust | .NET |
| --- | --- |
| `get_admin_capabilities` | `GetNewsletterAdminCapabilitiesAsync` |
| `list_admin_capabilities` | `ListNewsletterAdminCapabilitiesAsync` |

Not yet: `change_owner`, `create`, `delete`, `demote_admin`, `edit_message`, `edit_message_raw`, `get_admin_info`, `get_followers`, `get_messages`, `get_metadata`, `get_metadata_by_invite`, `get_my_addons`, `join`, `leave`, `list_subscribed`, `remove_picture`, `revoke_message`, `revoke_message_raw`, `send_poll`, `send_poll_vote`, `send_poll_vote_raw`, `send_reaction`, `send_reaction_raw`, `set_admin_mute`, `set_follower_mute`, `set_picture`, `subscribe_live_updates`, `update`.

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

## Voip (5/20)

| whatsapp-rust | .NET |
| --- | --- |
| `accept` | `AnswerCallAsync` |
| `call` | `PlaceCallAsync` |
| `create_call_link` | `CreateCallLinkAsync` |
| `reject` | `RejectCallAsync` |
| `reject_call` | `RejectCallAsync` |

Not yet: `accept_group_invite`, `admit_waiting_user`, `announce_muted`, `call_link`, `deny_waiting_user`, `group_call`, `group_call_by_id`, `join_call_link`, `preaccept_group_invite`, `preview_call_link`, `set_approval_required`, `set_hand_raised`, `set_screen_share`, `terminate`, `waiting_room_heartbeat`.
