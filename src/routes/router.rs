use axum::Router;

use crate::app_state::AppState;
use super::recipe_routes;
use super::ingredient_routes;

pub fn create_routes() -> Router<AppState> {
    Router::new()
        .nest("/api/recipes", recipe_routes::recipe_routes())
        .nest("/api/ingredients", ingredient_routes::ingredient_routes())
}