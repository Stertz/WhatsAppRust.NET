//! Extended WhatsApp Business, chat assignments, labels, bots, and own username endpoints.

use std::sync::Arc;

use axum::extract::{Query, State};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{Value, json};
use whatsapp_rust::features::{
    BusinessProfileUpdate, ChatAssignmentsReadiness, CollectionOptions, CoverPhotoUpload, Price, Product, ProductImage,
};
use whatsapp_rust::wacore::types::labels::ChatLabel;

use crate::api::{Answer, One, Shared, answer, connected, done, failed, invalid, jid};
use crate::session::Session;

pub fn routes() -> Router<Arc<Session>> {
    Router::new()
        .route("/v1/business/collections", get(collections))
        .route("/v1/business/order", get(order))
        .route("/v1/business/profile", put(update_profile))
        .route("/v1/business/cover-photo", put(set_cover_photo).delete(remove_cover_photo))
        .route("/v1/business/assignments/readiness", get(assignments_readiness))
        .route("/v1/business/agents", get(agents))
        .route("/v1/business/assignments/chat", get(assigned_agent))
        .route("/v1/business/assignments/agent", get(assigned_chats))
        .route("/v1/business/assignments", put(assign_chat).delete(unassign_chat))
        .route("/v1/labels/all", get(labels_all))
        .route("/v1/labels/full", put(write_label))
        .route("/v1/labels/rebuild", post(rebuild_labels))
        .route("/v1/bots", get(list_bots))
        .route("/v1/bots/hatch", get(hatch_profile))
        .route("/v1/account/username", get(own_username))
}

fn price_json(x: &Price) -> Value {
    json!({ "thousandths": x.amount_1000, "currency": x.currency })
}

fn product_json(x: &Product) -> Value {
    let image = |img: &ProductImage| img.original_image_url.clone().or(img.request_image_url.clone());
    json!({
        "id": x.id,
        "code": x.retailer_id,
        "name": x.name,
        "description": x.description,
        "url": x.url,
        "price": x.price.as_ref().map(price_json),
        "salePrice": x.sale_price.as_ref().map(|s| price_json(&s.price)),
        "isHidden": x.is_hidden.unwrap_or(false),
        "images": x.images.iter().filter_map(image).collect::<Vec<_>>(),
    })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CollectionsQuery {
    jid: String,
    after: Option<String>,
    visitor_token: Option<String>,
}

async fn collections(State(session): Shared, Query(asked): Query<CollectionsQuery>) -> Answer {
    let person = jid(&asked.jid)?;
    connected(&session)?;
    let mut options = CollectionOptions::default();
    if let Some(after) = asked.after {
        options = options.with_after(after);
    }
    let mut biz = session.client.business();
    if let Some(token) = asked.visitor_token.as_deref() {
        biz = biz.with_catalog_visitor_token(token);
    }
    let found = biz.get_collections(&person, &options).await.map_err(failed)?;
    answer(json!({
        "collections": found.collections.iter().map(|c| json!({
            "id": c.id,
            "name": c.name,
            "products": c.products.iter().map(product_json).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "after": found.after_cursor,
    }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct OrderQuery {
    jid: String,
    order_id: String,
    token: String,
}

async fn order(State(session): Shared, Query(asked): Query<OrderQuery>) -> Answer {
    let person = jid(&asked.jid)?;
    if asked.order_id.is_empty() || asked.token.is_empty() {
        return Err(invalid("Provide the order ID and token."));
    }
    connected(&session)?;
    let found = session.client.business().get_order(&person, &asked.order_id, &asked.token).await.map_err(failed)?;
    answer(json!({
        "products": found.products.iter().map(|p| json!({
            "id": p.id,
            "name": p.name,
            "price": p.price.as_ref().map(price_json),
            "quantity": p.quantity,
            "images": p.images.iter().filter_map(|i| i.original_image_url.clone().or(i.request_image_url.clone())).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "priceDetails": found.price_details.as_ref().map(|d| json!({
            "currency": d.currency,
            "subtotal": d.subtotal.as_ref().map(price_json),
            "total": d.total.as_ref().map(price_json),
        })),
        "creationTimestamp": found.creation_timestamp,
    }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProfileUpdateRequest {
    address: Option<String>,
    latitude: Option<f64>,
    longitude: Option<f64>,
    description: Option<String>,
    email: Option<String>,
    websites: Option<Vec<String>>,
    categories: Option<Vec<String>>,
}

async fn update_profile(State(session): Shared, Json(asked): Json<ProfileUpdateRequest>) -> Answer {
    let update = BusinessProfileUpdate {
        address: asked.address,
        latitude: asked.latitude,
        longitude: asked.longitude,
        description: asked.description,
        email: asked.email,
        websites: asked.websites,
        categories: asked.categories,
        ..Default::default()
    };
    connected(&session)?;
    session.client.business().update_profile(&update).await.map_err(failed)?;
    done()
}

#[derive(Deserialize)]
struct CoverPhoto {
    id: String,
    token: String,
    timestamp: i64,
}

async fn set_cover_photo(State(session): Shared, Json(asked): Json<CoverPhoto>) -> Answer {
    if asked.id.is_empty() || asked.token.is_empty() {
        return Err(invalid("Provide cover photo ID and token."));
    }
    connected(&session)?;
    session
        .client
        .business()
        .set_cover_photo(CoverPhotoUpload { id: asked.id, token: asked.token, timestamp: asked.timestamp })
        .await
        .map_err(failed)?;
    done()
}

#[derive(Deserialize)]
struct IdQuery {
    id: String,
}

async fn remove_cover_photo(State(session): Shared, Query(asked): Query<IdQuery>) -> Answer {
    if asked.id.is_empty() {
        return Err(invalid("Provide cover photo ID."));
    }
    connected(&session)?;
    session.client.business().remove_cover_photo(&asked.id).await.map_err(failed)?;
    done()
}

async fn assignments_readiness(State(session): Shared) -> Answer {
    let readiness = session.client.chat_assignments().readiness().await.map_err(failed)?;
    answer(json!({ "complete": readiness == ChatAssignmentsReadiness::Complete }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CompleteQuery {
    #[serde(default)]
    only_if_complete: bool,
}

async fn agents(State(session): Shared, Query(asked): Query<CompleteQuery>) -> Answer {
    let ca = session.client.chat_assignments();
    if asked.only_if_complete {
        let found = ca.agents_if_complete().await.map_err(failed)?;
        answer(json!({ "complete": found.is_some(), "agents": found.unwrap_or_default() }))
    } else {
        let found = ca.agents().await.map_err(failed)?;
        answer(json!({ "complete": true, "agents": found }))
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ChatAssignmentQuery {
    jid: String,
    #[serde(default)]
    only_if_complete: bool,
}

async fn assigned_agent(State(session): Shared, Query(asked): Query<ChatAssignmentQuery>) -> Answer {
    let chat = jid(&asked.jid)?;
    let ca = session.client.chat_assignments();
    if asked.only_if_complete {
        let found = ca.assigned_agent_if_complete(&chat).await.map_err(failed)?;
        answer(json!({ "complete": found.is_some(), "agent": found.flatten() }))
    } else {
        let found = ca.assigned_agent(&chat).await.map_err(failed)?;
        answer(json!({ "complete": true, "agent": found }))
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AgentChatsQuery {
    id: String,
    #[serde(default)]
    only_if_complete: bool,
}

async fn assigned_chats(State(session): Shared, Query(asked): Query<AgentChatsQuery>) -> Answer {
    if asked.id.is_empty() {
        return Err(invalid("Provide an agent ID."));
    }
    let ca = session.client.chat_assignments();
    if asked.only_if_complete {
        let found = ca.assigned_chats_if_complete(&asked.id).await.map_err(failed)?;
        answer(json!({
            "complete": found.is_some(),
            "chats": found.unwrap_or_default().iter().map(ToString::to_string).collect::<Vec<_>>(),
        }))
    } else {
        let found = ca.assigned_chats(&asked.id).await.map_err(failed)?;
        answer(json!({
            "complete": true,
            "chats": found.iter().map(ToString::to_string).collect::<Vec<_>>(),
        }))
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AssignChat {
    jid: String,
    agent_id: String,
}

async fn assign_chat(State(session): Shared, Json(asked): Json<AssignChat>) -> Answer {
    let chat = jid(&asked.jid)?;
    if asked.agent_id.is_empty() {
        return Err(invalid("Provide an agent ID."));
    }
    connected(&session)?;
    session.client.chat_assignments().assign_chat(&chat, &asked.agent_id).await.map_err(failed)?;
    done()
}

async fn unassign_chat(State(session): Shared, Query(asked): Query<One>) -> Answer {
    let chat = jid(&asked.jid)?;
    connected(&session)?;
    session.client.chat_assignments().unassign_chat(&chat).await.map_err(failed)?;
    done()
}

async fn labels_all(State(session): Shared) -> Answer {
    let found = session.client.labels().view_all().await.map_err(failed)?;
    answer(
        found
            .labels
            .iter()
            .map(|label| {
                let of = found.memberships.iter().filter(|x| x.label_id == label.id);
                json!({
                    "id": label.id,
                    "name": label.name,
                    "color": label.color,
                    "predefinedId": label.predefined_id,
                    "orderIndex": label.order_index,
                    "isActive": label.is_active,
                    "listType": label.list_type,
                    "isImmutable": label.is_immutable,
                    "chats": of.map(|x| x.chat_jid.to_string()).collect::<Vec<_>>(),
                })
            })
            .collect::<Vec<_>>(),
    )
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FullLabel {
    id: String,
    name: String,
    color: Option<i32>,
    predefined_id: Option<i32>,
    order_index: Option<i32>,
    is_active: Option<bool>,
    list_type: Option<i32>,
    is_immutable: Option<bool>,
}

async fn write_label(State(session): Shared, Json(asked): Json<FullLabel>) -> Answer {
    if asked.id.is_empty() || asked.name.trim().is_empty() {
        return Err(invalid("Provide the ID and name of the label."));
    }
    let mut label = ChatLabel::new(asked.id, asked.name.trim());
    label.color = asked.color;
    label.predefined_id = asked.predefined_id;
    label.order_index = asked.order_index;
    label.is_active = asked.is_active;
    label.list_type = asked.list_type;
    label.is_immutable = asked.is_immutable;
    connected(&session)?;
    session.client.labels().write_label(&label).await.map_err(failed)?;
    done()
}

async fn rebuild_labels(State(session): Shared) -> Answer {
    connected(&session)?;
    let rebuilt = session.client.labels().rebuild().await.map_err(failed)?;
    answer(json!({
        "complete": rebuilt.is_complete(),
        "labels": rebuilt.view.labels.len(),
    }))
}

async fn list_bots(State(session): Shared) -> Answer {
    connected(&session)?;
    let found = session.client.bots().list().await.map_err(failed)?;
    answer(json!({
        "bhash": found.bhash,
        "sections": found.sections.iter().map(|s| json!({
            "name": s.name,
            "bots": s.bots.iter().map(|b| json!({
                "jid": b.jid.to_string(),
                "personaId": b.persona_id,
            })).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
    }))
}

async fn hatch_profile(State(session): Shared) -> Answer {
    let found = session.client.bots().hatch_profile().await;
    answer(found.map(|p| json!({ "name": p.name, "profileThumb": p.profile_thumb })))
}

async fn own_username(State(session): Shared) -> Answer {
    connected(&session)?;
    let found = session.client.mex().get_username().await.map_err(failed)?;
    answer(found.map(|u| json!({ "username": u.username, "state": u.state, "key": u.key })))
}
