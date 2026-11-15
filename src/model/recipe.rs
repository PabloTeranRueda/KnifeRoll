use crate::model::recipe_ingredient::{RecipeIngredient,IncomingRecipeIngredient};
// Recipe retrieved from DB (get)
pub struct StoredRecipe{
    pub id:i32,
    pub name:String,
    pub instructions:String,
}

// Recipe to be inserted in DB (post)
pub struct NewRecipe{
    pub name:String,
    pub instructions:String,
}

// Recipe with all ingredients. This is a joined information from tables 'recipes' and 'recipes-ingredients'
pub struct Recipe{
    pub id:i32,
    pub name:String,
    pub instructions:String,
    pub recipe_ingredients_list:Vec<RecipeIngredient>
}

pub struct IncomingRecipe{
    pub name:String,
    pub instructions:String,
    pub recipe_ingredients_list:Vec<IncomingRecipeIngredient>
}
