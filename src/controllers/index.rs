use crate::{AppState, errors::AppError, matter::DeviceInfo};
use askama::Template;
use axum::{extract::State, response::Html};
use futures::future::join_all;
use std::sync::Arc;

pub async fn index(State(state): State<Arc<AppState>>) -> Result<Html<String>, AppError> {
    let nodes = state.matter_controller.nodes().await?;

    let nodes = join_all(
        nodes
            .into_iter()
            .map(|node| DeviceInfo::for_node(node, &state.matter_controller)),
    )
    .await;

    let template = IndexTemplate { nodes };
    Ok(Html(template.render()?))
}

#[derive(Template)]
#[template(path = "index.html")]
struct IndexTemplate {
    nodes: Vec<DeviceInfo>,
}
