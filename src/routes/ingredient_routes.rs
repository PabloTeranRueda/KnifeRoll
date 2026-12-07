use axum::{
    routing::{get, post, put, delete},
    Router,
};

use crate::{
    app_state::AppState,
    controller::ingredient_controller,
};

pub fn ingredient_routes() -> Router<AppState> {
    Router::new()
        .route(
            "/",
        get(ingredient_controller::find_all)
                .post(ingredient_controller::create),
        )

        .route(
            "/{id}",
            get(ingredient_controller::find_one_by_id)
                .put(ingredient_controller::update)
                .delete(ingredient_controller::delete),
        )
}