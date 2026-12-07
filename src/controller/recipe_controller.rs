use axum::{
    Json, extract::{Path,State}, http::StatusCode
};

use crate::{
            app_state::AppState, model::{
                                        recipe::{Recipe},
                                        dto::recipe_dto::IncomingRecipe
                                    }
        };

pub async fn find_one_by_id(
                        State(state):State<AppState>,
                        Path(id):Path<i32>
                        ) -> Result<Json<Recipe>, StatusCode> {
                            let recipe = state.recipe_service.find_one_by_id(id).await.map_err(|_| StatusCode::NOT_FOUND)?;
                            Ok(Json(recipe))
                        }
pub async fn find_one_by_name(
                        State(state):State<AppState>,
                        Path(name):Path<String>
                        ) ->  Result<Json<Recipe>, StatusCode> {
                            let recipe = state.recipe_service.find_one_by_name(name).await.map_err(|_| StatusCode::NOT_FOUND)?;
                            Ok(Json(recipe))
                        }
pub async fn find_all(
                    State(state):State<AppState>,
                    ) ->  Result<Json<Vec<Recipe>>, StatusCode> {
                        let recipes = state.recipe_service.find_all().await.map_err(|_| StatusCode::NOT_FOUND)?;
                        Ok(Json(recipes))
                    }
pub async fn create(
                    State(state):State<AppState>,
                    Json(payload): Json<IncomingRecipe>
                    ) ->  Result<Json<Recipe>, StatusCode> {
                        let incoming_recipe = IncomingRecipe { 
                                                                                        name: (payload.name), 
                                                                                        instructions: (payload.instructions), 
                                                                                        recipe_ingredients_list: (payload.recipe_ingredients_list)
                                                                                    };
                        let recipe = state.recipe_service.create(incoming_recipe).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
                        Ok(Json(recipe))
                    }
pub async fn update(
                    State(state):State<AppState>,
                    Json(payload): Json<IncomingRecipe>
                    )->  Result<Json<Recipe>, StatusCode> {
                        let incoming_recipe = IncomingRecipe { 
                                                                                        name: (payload.name), 
                                                                                        instructions: (payload.instructions), 
                                                                                        recipe_ingredients_list: (payload.recipe_ingredients_list)
                                                                                    };
                        let recipe = state.recipe_service.update(incoming_recipe).await.map_err(|_| StatusCode::NOT_FOUND)?;
                        Ok(Json(recipe))
                    }
pub async fn delete(
                    State(state):State<AppState>,
                    Json(payload): Json<IncomingRecipe>
                    ) ->  Result<Json<Recipe>, StatusCode> {
                        let incoming_recipe = IncomingRecipe { 
                                                                            name: (payload.name), 
                                                                            instructions: (payload.instructions), 
                                                                            recipe_ingredients_list: (payload.recipe_ingredients_list)
                                                                            };
                        let recipe = state.recipe_service.delete(incoming_recipe.name).await.map_err(|_| StatusCode::NOT_FOUND)?;
                        Ok(Json(recipe))
                    }
