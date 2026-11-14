use sqlx::types::Decimal;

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