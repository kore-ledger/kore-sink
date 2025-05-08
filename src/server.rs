use std::sync::Arc;

use axum::{extract::Path, routing::{get, post}, Extension, Json, Router};
use serde_json::Value;
use tower::ServiceBuilder;

use crate::{
    error::Error,
    mongo::MongoDB,
    
};

async fn handler_post_sink(
    Path(subject_id): Path<String>,
    Extension(db): Extension<Arc<MongoDB>>,
    Json(payload): Json<Value>,
) -> Result<Json<String>, Error> {
    db.post_value(payload, &subject_id).await?;

    Ok(Json("Ok".to_owned()))
}

async fn handler_get_sink(
    Path(subject_id): Path<String>,
    Extension(db): Extension<Arc<MongoDB>>,
) -> Result<Json<Vec<Value>>, Error> {
    let vec_value = db.get_value(&subject_id).await?;

    Ok(Json(vec_value))
}

pub fn build_routes(db: MongoDB) -> Router {
    let data_base_state = Arc::new(db);

    let public = Router::new()
        .route("/sink/{subject_id}", post(handler_post_sink))
        .route("/sink/{subject_id}", get(handler_get_sink))
        .layer(ServiceBuilder::new().layer(Extension(data_base_state)));

    Router::new().merge(public)
}
