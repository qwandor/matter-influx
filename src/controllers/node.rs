use crate::{AppState, errors::AppError, matter::DeviceInfo};
use askama::Template;
use axum::{
    extract::{Path, State},
    response::Html,
};
use eyre::OptionExt;
use std::sync::Arc;

pub async fn node(
    State(state): State<Arc<AppState>>,
    Path(node_id): Path<u64>,
) -> Result<Html<String>, AppError> {
    let nodes = state.matter_controller.nodes().await?;
    let node_info = nodes
        .into_iter()
        .find(|node| node.node_id == node_id)
        // TODO: Send 404 instead.
        .ok_or_eyre("No such node id")?;
    let node = DeviceInfo::for_node(node_info, &state.matter_controller).await;
    let template = NodeTemplate { node };
    Ok(Html(template.render()?))
}

#[derive(Template)]
#[template(path = "node.html")]
struct NodeTemplate {
    node: DeviceInfo,
}
