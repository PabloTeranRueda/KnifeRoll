use serde::{Deserialize, Serialize};

use crate::enums::ingredient_type_enum::IngredientTypeEnum;

#[derive(Serialize, Deserialize)]
pub struct IncomingIngredient {
    // Ingredient incoming from request
    pub name: String,
    pub ingredient_type: IngredientTypeEnum,
}
