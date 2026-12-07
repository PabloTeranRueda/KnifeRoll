use std::sync::Arc;

use crate::services::{
                        ingredient_service::IngredientService,
                        recipe_service::RecipeService
                    };

#[derive(Clone)]
pub struct AppState{
    pub ingredient_service: Arc<IngredientService>,
    pub recipe_service: Arc<RecipeService>
}
