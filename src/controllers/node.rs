use crate::{AppState, errors::AppError, matter::DeviceInfo};
use askama::Template;
use axum::{
    Form,
    extract::{Path, State},
    response::Html,
};
use eyre::{OptionExt, Report};
use matter_controller::{MatterController, NodeInfo};
use serde::Deserialize;
use std::sync::Arc;

pub async fn node(
    State(state): State<Arc<AppState>>,
    Path(node_id): Path<u64>,
) -> Result<Html<String>, AppError> {
    let node_info = node_by_id(&state.matter_controller, node_id)
        .await?
        // TODO: Send 404 instead.
        .ok_or_eyre("No such node id")?;
    let node = DeviceInfo::for_node(node_info, &state.matter_controller).await;
    let template = NodeTemplate { node };
    Ok(Html(template.render()?))
}

pub async fn submit(
    State(state): State<Arc<AppState>>,
    Path(node_id): Path<u64>,
    Form(form): Form<UpdateForm>,
) -> Result<Html<String>, AppError> {
    let node = state.matter_controller.node(node_id);
    if let Some(name) = form.name {
        // TODO: Rename the node
    } else if form.remove.unwrap_or_default() {
        //node.remove_fabric(state.config.matter_fabric_id).await?;
        // TODO: Fall back to MatterController::forget_node?
    }
    self::node(State(state), Path(node_id)).await
}

async fn node_by_id(
    matter_controller: &MatterController,
    node_id: u64,
) -> Result<Option<NodeInfo>, Report> {
    let nodes = matter_controller.nodes().await?;
    let node_info = nodes.into_iter().find(|node| node.node_id == node_id);
    Ok(node_info)
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
pub struct UpdateForm {
    name: Option<String>,
    remove: Option<bool>,
}

#[derive(Template)]
#[template(path = "node.html")]
struct NodeTemplate {
    node: DeviceInfo,
}
