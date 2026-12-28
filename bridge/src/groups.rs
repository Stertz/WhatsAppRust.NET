//! What an admin does with a group: its settings, its invitation and who asks to enter.

use std::sync::Arc;

use axum::extract::{Query, State};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use chrono::DateTime;
use serde::Deserialize;
use serde_json::json;
use whatsapp_rust::Jid;
use whatsapp_rust::features::{
    GroupDescription, GroupSubject, JoinGroupResult, MemberAddMode, MembershipApprovalMode, PreviousDescription,
    SubgroupKind,
};
use whatsapp_rust::wacore_binary::JidExt as _;

use crate::api::{
    Answer, One, Refusal, Shared, answer, changes, connected, describe, done, failed, invalid, jid, jids,
};
use crate::session::Session;

pub fn routes() -> Router<Arc<Session>> {
    Router::new()
        .route("/v1/groups/settings", put(change))
        .route("/v1/groups/invite", get(invite).post(new_invite))
        .route("/v1/groups/invite/info", get(invited_to))
        .route("/v1/groups/join", post(join))
        .route("/v1/groups/requests", get(requests).post(answer_requests))
        .route("/v1/groups/photo", axum::routing::delete(remove_photo))
        .route("/v1/communities/leave", post(leave_community))
        .route("/v1/communities/subgroups/join", post(join_subgroup))
        .route("/v1/communities/suggestions", put(set_subgroup_suggestions))
}

fn group(text: &str) -> Result<Jid, Refusal> {
    let group = jid(text)?;
    if group.is_group() { Ok(group) } else { Err(invalid("Provide a group.")) }
}

/// Only what is given changes.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Settings {
    name: Option<String>,
    /// Empty takes the description away.
    description: Option<String>,
    only_admins_send: Option<bool>,
    only_admins_edit: Option<bool>,
    only_admins_add: Option<bool>,
    admins_approve: Option<bool>,
    disappearing_seconds: Option<u32>,
}

async fn change(State(session): Shared, Query(target): Query<One>, Json(asked): Json<Settings>) -> Answer {
    let jid = group(&target.jid)?;
    let name = asked
        .name
        .map(|x| Some(x.trim().to_owned()).filter(|x| !x.is_empty()).and_then(|x| GroupSubject::new(x).ok()))
        .map(|x| x.ok_or_else(|| invalid("Provide a name that fits.")))
        .transpose()?;
    let description = asked
        .description
        .map(|x| if x.is_empty() { Ok(None) } else { GroupDescription::new(x).map(Some) })
        .transpose()
        .map_err(|_| invalid("Provide a description that fits."))?;
    connected(&session)?;
    let groups = session.client.groups();
    if let Some(name) = name {
        groups.set_subject(&jid, name).await.map_err(failed)?;
    }
    if let Some(description) = description {
        groups.set_description(&jid, description, PreviousDescription::Resolve).await.map_err(failed)?;
    }
    if let Some(on) = asked.only_admins_send {
        groups.set_announce(&jid, on).await.map_err(failed)?;
    }
    if let Some(on) = asked.only_admins_edit {
        groups.set_locked(&jid, on).await.map_err(failed)?;
    }
    if let Some(on) = asked.only_admins_add {
        let mode = if on { MemberAddMode::AdminAdd } else { MemberAddMode::AllMemberAdd };
        groups.set_member_add_mode(&jid, mode).await.map_err(failed)?;
    }
    if let Some(on) = asked.admins_approve {
        let mode = if on { MembershipApprovalMode::On } else { MembershipApprovalMode::Off };
        groups.set_membership_approval(&jid, mode).await.map_err(failed)?;
    }
    if let Some(seconds) = asked.disappearing_seconds {
        groups.set_ephemeral(&jid, seconds).await.map_err(failed)?;
    }
    done()
}

async fn invite(State(session): Shared, Query(target): Query<One>) -> Answer {
    link(&session, &target, false).await
}

/// The link given before stops working.
async fn new_invite(State(session): Shared, Query(target): Query<One>) -> Answer {
    link(&session, &target, true).await
}

async fn link(session: &Session, target: &One, reset: bool) -> Answer {
    let jid = group(&target.jid)?;
    connected(session)?;
    answer(session.client.groups().get_invite_link(&jid, reset).await.map_err(failed)?)
}

#[derive(Deserialize)]
struct Invite {
    /// The link or only its code.
    code: String,
}

async fn invited_to(State(session): Shared, Query(asked): Query<Invite>) -> Answer {
    let code = code(&asked.code)?;
    connected(&session)?;
    answer(describe(&session.client.groups().get_invite_info(code).await.map_err(failed)?))
}

async fn join(State(session): Shared, Json(asked): Json<Invite>) -> Answer {
    let code = code(&asked.code)?;
    connected(&session)?;
    let joined = session.client.groups().join_with_invite_code(code).await.map_err(failed)?;
    let waits = matches!(joined, JoinGroupResult::PendingApproval(_));
    answer(json!({ "jid": joined.group_jid().to_string(), "waitsApproval": waits }))
}

fn code(text: &str) -> Result<&str, Refusal> {
    let last = text.trim().rsplit('/').next().unwrap_or_default();
    let code = last.split('?').next().unwrap_or_default();
    let known = !code.is_empty() && code.bytes().all(|x| x.is_ascii_alphanumeric() || x == b'_' || x == b'-');
    if known { Ok(code) } else { Err(invalid("Provide the link of the invitation.")) }
}

async fn requests(State(session): Shared, Query(target): Query<One>) -> Answer {
    let jid = group(&target.jid)?;
    connected(&session)?;
    let found = session.client.groups().get_membership_requests(&jid).await.map_err(failed)?;
    let when = |at: Option<u64>| at.and_then(|x| DateTime::from_timestamp(x as i64, 0)).map(|x| x.to_rfc3339());
    answer(
        found
            .iter()
            .map(|x| json!({ "jid": x.jid.to_string(), "requestedAt": when(x.request_time) }))
            .collect::<Vec<_>>(),
    )
}

#[derive(Deserialize)]
struct Decision {
    participants: Vec<String>,
    approve: bool,
}

async fn answer_requests(State(session): Shared, Query(target): Query<One>, Json(asked): Json<Decision>) -> Answer {
    let jid = group(&target.jid)?;
    let people = jids(&asked.participants)?;
    if people.is_empty() {
        return Err(invalid("Provide the people."));
    }
    connected(&session)?;
    let groups = session.client.groups();
    let answers = if asked.approve {
        groups.approve_membership_requests(&jid, &people).await
    } else {
        groups.reject_membership_requests(&jid, &people).await
    };
    answer(changes(&answers.map_err(failed)?))
}

async fn remove_photo(State(session): Shared, Query(target): Query<One>) -> Answer {
    let jid = group(&target.jid)?;
    connected(&session)?;
    session.client.groups().remove_profile_picture(&jid).await.map_err(failed)?;
    done()
}

async fn leave_community(State(session): Shared, Json(asked): Json<One>) -> Answer {
    let jid = group(&asked.jid)?;
    connected(&session)?;
    session.client.community().leave(&jid).await.map_err(failed)?;
    done()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct JoinSubgroup {
    community_jid: String,
    subgroup_jid: String,
    #[serde(default)]
    kind: String,
}

async fn join_subgroup(State(session): Shared, Json(asked): Json<JoinSubgroup>) -> Answer {
    let community = group(&asked.community_jid)?;
    let subgroup = group(&asked.subgroup_jid)?;
    let kind = match asked.kind.as_str() {
        "" | "regular" => SubgroupKind::Regular,
        "announcement" => SubgroupKind::Announcement,
        "general" => SubgroupKind::General,
        _ => return Err(invalid("Provide a subgroup kind: regular, announcement or general.")),
    };
    connected(&session)?;
    let joined =
        session.client.community().join_subgroup_with_kind(&community, &subgroup, kind).await.map_err(failed)?;
    let waits = matches!(joined, JoinGroupResult::PendingApproval(_));
    answer(json!({ "jid": joined.group_jid().to_string(), "waitsApproval": waits }))
}

#[derive(Deserialize)]
struct Suggestions {
    jid: String,
    enabled: bool,
}

async fn set_subgroup_suggestions(State(session): Shared, Json(asked): Json<Suggestions>) -> Answer {
    let jid = group(&asked.jid)?;
    connected(&session)?;
    session.client.community().set_allow_subgroup_suggestions(&jid, asked.enabled).await.map_err(failed)?;
    done()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_invitation_is_its_link_or_its_code() {
        for text in ["AbC123", "https://chat.whatsapp.com/AbC123", " https://chat.whatsapp.com/AbC123?mode=ac "] {
            assert_eq!(code(text).ok(), Some("AbC123"), "{text}");
        }
        assert!(code("").is_err() && code("https://chat.whatsapp.com/").is_err() && code("a b").is_err());
    }
}
