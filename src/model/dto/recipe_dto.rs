use serde::{Deserialize, Serialize};

use crate::model::dto::recipe_ingredient_dto::IncomingRecipeIngredient;

#[derive(Serialize, Deserialize)]
pub struct IncomingRecipe {
    pub name: String,
    pub instructions: String,
    pub recipe_ingredients_list: Vec<IncomingRecipeIngredient>,
}
