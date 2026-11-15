use crate::enums::ingredient_type_enum::IngredientTypeEnum;

pub struct RawStoredIngredient{
    // Ingredient retrieved from DB, with type as String (Get)
    pub id:i32,
    pub name:String,
    pub ingredient_type:String
}
pub struct StoredIngredient{
    // Ingredient retrieved from DB, with type already converted into Enum
    pub id:i32,
    pub name:String,
    pub ingredient_type:IngredientTypeEnum
}

pub struct NewIngredient{
    // Ingredient to be inserted (Post)
    pub name:String,
    pub ingredient_type:IngredientTypeEnum
}

pub struct IncomingIngredient{
    // Ingredient incoming from request
    pub name:String,
    pub ingredient_type:IngredientTypeEnum
}