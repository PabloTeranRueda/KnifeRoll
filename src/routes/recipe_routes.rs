use axum::{
    routing::{get, post, put, delete},
    Router,
};

use crate::{
    app_state::AppState,
    controller::recipe_controller,
};

pub fn recipe_routes() -> Router<AppState> {
    Router::new()
        .route(
            "/",
        get(recipe_controller::find_all)
                .post(recipe_controller::create),
        )

        .route(
            "/{id}",
            get(recipe_controller::find_one_by_id)
                .put(recipe_controller::update)
                .delete(recipe_controller::delete),
        )
}