use axum::{
    Json, extract::{Path,State}, http::StatusCode
};

use crate::{
            app_state::AppState, model::{
                                        ingredient::StoredIngredient,
                                        dto::ingredient_dto::IncomingIngredient
                                    }
        };

pub async fn find_one_by_id(
                        State(state):State<AppState>,
                        Path(id):Path<i32>
                        ) -> Result<Json<StoredIngredient>, StatusCode> {
                            let ingredient = state.ingredient_service.find_one_by_id(id).await.map_err(|_| StatusCode::NOT_FOUND)?;
                            Ok(Json(ingredient))
                        }
pub async fn find_one_by_name(
                        State(state):State<AppState>,
                        Path(name):Path<String>
                        ) ->  Result<Json<StoredIngredient>, StatusCode> {
                            let ingredient = state.ingredient_service.find_one_by_name(name).await.map_err(|_| StatusCode::NOT_FOUND)?;
                            Ok(Json(ingredient))
                        }
pub async fn find_all(
                    State(state):State<AppState>,
                    ) ->  Result<Json<Vec<StoredIngredient>>, StatusCode> {
                        let ingredients = state.ingredient_service.find_all().await.map_err(|_| StatusCode::NOT_FOUND)?;
                        Ok(Json(ingredients))
                    }
pub async fn create(
                    State(state):State<AppState>,
                    Json(payload): Json<IncomingIngredient>
                    ) ->  Result<Json<StoredIngredient>, StatusCode> {
                        let incoming_ingredient = IncomingIngredient { 
                                                                                        name: (payload.name), 
                                                                                        ingredient_type: (payload.ingredient_type)
                                                                                    };
                        let ingredient = state.ingredient_service.create(incoming_ingredient).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
                        Ok(Json(ingredient))
                    }
pub async fn update(
                    State(state):State<AppState>,
                    Json(payload): Json<IncomingIngredient>
                    )->  Result<Json<StoredIngredient>, StatusCode> {
                        let incoming_ingredient = IncomingIngredient { 
                                                                                        name: (payload.name), 
                                                                                        ingredient_type: (payload.ingredient_type)
                                                                                    };
                        let ingredient = state.ingredient_service.update(incoming_ingredient).await.map_err(|_| StatusCode::NOT_FOUND)?;
                        Ok(Json(ingredient))
                    }
pub async fn delete(
                    State(state):State<AppState>,
                    Json(payload): Json<IncomingIngredient>
                    ) ->  Result<Json<StoredIngredient>, StatusCode> {
                        let incoming_ingredient = IncomingIngredient { 
                                                                            name: (payload.name), 
                                                                            ingredient_type: (payload.ingredient_type)
                                                                            };
                        let ingredient = state.ingredient_service.delete(incoming_ingredient).await.map_err(|_| StatusCode::NOT_FOUND)?;
                        Ok(Json(ingredient))
                    }