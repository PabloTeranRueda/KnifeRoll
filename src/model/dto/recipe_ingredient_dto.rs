use serde::{Deserialize, Serialize};
use sqlx::types::Decimal;

use crate::model::dto::ingredient_dto::IncomingIngredient;

// Representation of an incoming record of recipe's ingredient
#[derive(Serialize, Deserialize)]
pub struct IncomingRecipeIngredient {
    pub ingredient: IncomingIngredient,
    pub quantity: Decimal,
    pub unit: String,
}
