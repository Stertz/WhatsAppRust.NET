//! WhatsApp Communities: creation, subgroups, linking, membership and settings.

use std::sync::Arc;

use axum::extract::{Query, State};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{Value, json};
use whatsapp_rust::Jid;
use whatsapp_rust::features::{
    CommunitySubgroup, CreateCommunityOptions, CreateSubgroupOptions, GroupDescription, JoinGroupResult,
    ParticipantType, SubgroupKind, SubgroupVisibility,
};
use whatsapp_rust::wacore_binary::JidExt as _;

use crate::api::{
    Answer, One, Refusal, Shared, answer, changes, connected, describe, done, failed, invalid, jid, jids,
};
use crate::session::Session;

pub fn routes() -> Router<Arc<Session>> {
    Router::new()
        .route("/v1/communities", get(list).post(create).delete(deactivate))
        .route("/v1/communities/metadata", get(metadata))
        .route("/v1/communities/leave", post(leave))
        .route("/v1/communities/suggestions", put(set_suggestions))
        .route("/v1/communities/subgroups", get(subgroups).post(create_subgroup))
        .route("/v1/communities/subgroups/counts", get(subgroup_counts))
        .route("/v1/communities/subgroups/info", get(query_subgroup))
        .route("/v1/communities/subgroups/join", post(join_subgroup))
        .route("/v1/communities/subgroups/link", post(link_subgroups))
        .route("/v1/communities/subgroups/unlink", post(unlink_subgroups))
        .route("/v1/communities/participants", get(participants))
        .route("/v1/communities/participants/remove", post(remove_participants))
}

fn group(text: &str) -> Result<Jid, Refusal> {
    let group = jid(text)?;
    if group.is_group() { Ok(group) } else { Err(invalid("Provide a group or community.")) }
}

fn subgroup_json(s: &CommunitySubgroup) -> Value {
    let kind = match s.kind {
        SubgroupKind::Announcement => "announcement",
        SubgroupKind::General => "general",
        _ => "regular",
    };
    let visibility = match s.visibility {
        SubgroupVisibility::Hidden => "hidden",
        _ => "visible",
    };
    json!({
        "jid": s.id.to_string(),
        "name": s.subject,
        "participantCount": s.participant_count,
        "creation": s.creation,
        "owner": s.owner.as_ref().map(ToString::to_string),
        "kind": kind,
        "visibility": visibility,
    })
}

async fn list(State(session): Shared) -> Answer {
    connected(&session)?;
    let found = session.client.community().list_participating().await.map_err(failed)?;
    answer(
        found
            .iter()
            .map(|g| {
                json!({
                    "jid": g.id.to_string(),
                    "name": g.subject,
                    "participantCount": g.participant_count,
                })
            })
            .collect::<Vec<_>>(),
    )
}

async fn metadata(State(session): Shared) -> Answer {
    connected(&session)?;
    let found = session.client.community().fetch_participating_metadata().await.map_err(failed)?;
    let mut entries = serde_json::Map::new();
    for (jid, meta) in found {
        entries.insert(jid.to_string(), describe(&meta));
    }
    answer(entries)
}

#[derive(Deserialize)]
struct NewCommunity {
    name: String,
    description: Option<String>,
}

async fn create(State(session): Shared, Json(asked): Json<NewCommunity>) -> Answer {
    let mut options =
        CreateCommunityOptions::new(asked.name.trim()).map_err(|_| invalid("Provide a community name that fits."))?;
    if let Some(desc) = asked.description.filter(|x| !x.is_empty()) {
        let desc = GroupDescription::new(desc).map_err(|_| invalid("Provide a description that fits."))?;
        options = options.with_description(desc);
    }
    connected(&session)?;
    let created = session.client.community().create(options).await.map_err(failed)?;
    answer(describe(&created.metadata))
}

async fn deactivate(State(session): Shared, Query(target): Query<One>) -> Answer {
    let jid = group(&target.jid)?;
    connected(&session)?;
    session.client.community().deactivate(jid).await.map_err(failed)?;
    done()
}

async fn leave(State(session): Shared, Json(asked): Json<One>) -> Answer {
    let jid = group(&asked.jid)?;
    connected(&session)?;
    session.client.community().leave(&jid).await.map_err(failed)?;
    done()
}

#[derive(Deserialize)]
struct Suggestions {
    jid: String,
    enabled: bool,
}

async fn set_suggestions(State(session): Shared, Json(asked): Json<Suggestions>) -> Answer {
    let jid = group(&asked.jid)?;
    connected(&session)?;
    session.client.community().set_allow_subgroup_suggestions(&jid, asked.enabled).await.map_err(failed)?;
    done()
}

async fn subgroups(State(session): Shared, Query(target): Query<One>) -> Answer {
    let jid = group(&target.jid)?;
    connected(&session)?;
    let found = session.client.community().get_subgroups(&jid).await.map_err(failed)?;
    answer(found.iter().map(subgroup_json).collect::<Vec<_>>())
}

async fn subgroup_counts(State(session): Shared, Query(target): Query<One>) -> Answer {
    let jid = group(&target.jid)?;
    connected(&session)?;
    let found = session.client.community().get_subgroup_participant_counts(&jid).await.map_err(failed)?;
    let mut entries = serde_json::Map::new();
    for (sub_jid, count) in found {
        entries.insert(sub_jid.to_string(), json!(count));
    }
    answer(entries)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SubgroupRef {
    community_jid: String,
    subgroup_jid: String,
}

async fn query_subgroup(State(session): Shared, Query(asked): Query<SubgroupRef>) -> Answer {
    let community = group(&asked.community_jid)?;
    let subgroup = group(&asked.subgroup_jid)?;
    connected(&session)?;
    let found = session.client.community().query_linked_group(community, subgroup).await.map_err(failed)?;
    answer(describe(&found))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NewSubgroup {
    community_jid: String,
    name: String,
    #[serde(default)]
    participants: Vec<String>,
    #[serde(default)]
    hidden: bool,
}

async fn create_subgroup(State(session): Shared, Json(asked): Json<NewSubgroup>) -> Answer {
    let community = group(&asked.community_jid)?;
    let people = jids(&asked.participants)?;
    let name = asked.name.trim();
    if name.is_empty() {
        return Err(invalid("Provide a subgroup name."));
    }
    let visibility = if asked.hidden { SubgroupVisibility::Hidden } else { SubgroupVisibility::Visible };
    let options = CreateSubgroupOptions::new(name, &people, community).with_visibility(visibility);
    connected(&session)?;
    let created = session.client.community().create_subgroup_with_options(options).await.map_err(failed)?;
    answer(describe(&created.metadata))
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
#[serde(rename_all = "camelCase")]
struct LinkSubgroups {
    community_jid: String,
    subgroups: Vec<String>,
}

async fn link_subgroups(State(session): Shared, Json(asked): Json<LinkSubgroups>) -> Answer {
    let community = group(&asked.community_jid)?;
    let groups: Vec<Jid> = asked.subgroups.iter().map(|x| group(x)).collect::<Result<_, _>>()?;
    if groups.is_empty() {
        return Err(invalid("Provide at least one subgroup."));
    }
    connected(&session)?;
    let result = session.client.community().link_subgroups(community, &groups).await.map_err(failed)?;
    answer(json!({
        "succeeded": result.linked_jids.iter().map(ToString::to_string).collect::<Vec<_>>(),
        "failed": result.failed_groups.iter().map(|f| json!({
            "jid": f.jid.to_string(),
            "error": f.code,
        })).collect::<Vec<_>>(),
    }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct UnlinkSubgroups {
    community_jid: String,
    subgroups: Vec<String>,
    #[serde(default)]
    remove_orphan_members: bool,
}

async fn unlink_subgroups(State(session): Shared, Json(asked): Json<UnlinkSubgroups>) -> Answer {
    let community = group(&asked.community_jid)?;
    let groups: Vec<Jid> = asked.subgroups.iter().map(|x| group(x)).collect::<Result<_, _>>()?;
    if groups.is_empty() {
        return Err(invalid("Provide at least one subgroup."));
    }
    connected(&session)?;
    let result = session
        .client
        .community()
        .unlink_subgroups(community, &groups, asked.remove_orphan_members)
        .await
        .map_err(failed)?;
    answer(json!({
        "succeeded": result.unlinked_jids.iter().map(ToString::to_string).collect::<Vec<_>>(),
        "failed": result.failed_groups.iter().map(|f| json!({
            "jid": f.jid.to_string(),
            "error": f.code,
        })).collect::<Vec<_>>(),
    }))
}

async fn participants(State(session): Shared, Query(target): Query<One>) -> Answer {
    let community = group(&target.jid)?;
    connected(&session)?;
    let found = session.client.community().get_linked_groups_participants(community).await.map_err(failed)?;
    answer(
        found
            .iter()
            .map(|x| {
                json!({
                    "jid": x.jid.to_string(),
                    "phoneNumber": x.phone_number.as_ref().map(ToString::to_string),
                    "isAdmin": x.participant_type != ParticipantType::Member,
                    "isSuperAdmin": x.participant_type == ParticipantType::SuperAdmin,
                })
            })
            .collect::<Vec<_>>(),
    )
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RemoveParticipants {
    community_jid: String,
    participants: Vec<String>,
}

async fn remove_participants(State(session): Shared, Json(asked): Json<RemoveParticipants>) -> Answer {
    let community = group(&asked.community_jid)?;
    let people = jids(&asked.participants)?;
    if people.is_empty() {
        return Err(invalid("Provide the people to remove."));
    }
    connected(&session)?;
    let answers = session.client.community().remove_participants(community, &people).await.map_err(failed)?;
    answer(changes(&answers))
}
