use sqlx::types::Decimal;
use crate::model::ingredient::{StoredIngredient,IncomingIngredient};

// Recipe ingredient row already stored in DB (get)
pub struct StoredRecipeIngredient{
    pub id:i32,
    pub recipe_id:i32,
    pub ingredient_id:i32,
    pub quantity:Decimal,
    pub unit:String
}

// Recipe ingredient row to be stored in DB (post)
pub struct NewRecipeIngredient{
    pub recipe_id:i32,
    pub ingredient_id:i32,
    pub quantity:Decimal,
    pub unit:String
}

// Representation of a record of recipe's ingredient with whole ingredient object
pub struct RecipeIngredient {
    pub id: i32,
    pub ingredient: StoredIngredient,
    pub quantity: Decimal,
    pub unit: String,
}

// Representation of an incoming record of recipe's ingredient
pub struct IncomingRecipeIngredient {
    pub ingredient: IncomingIngredient,
    pub quantity: Decimal,
    pub unit: String,
}