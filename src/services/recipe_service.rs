use crate::{model::{
                recipe::{
                        NewRecipe,
                        Recipe,
                        StoredRecipe
                    },
                recipe_ingredient::RecipeIngredient
                },
            repository::{
                    ingredient_repository::IngredientRepository,
                    recipe_ingredient_repository::RecipeIngredientRepository,
                    recipe_repository::RecipeRepository
                }
            };

pub struct RecipeService {
    recipe_repository: RecipeRepository,
    ingredient_repository: IngredientRepository,
    recipe_ingredient_repository:RecipeIngredientRepository
}

impl RecipeService {
    pub async fn find_one_by_id(&self, id:i32) -> Result<Recipe, sqlx::Error> {
        let mut ingredients_list: Vec<RecipeIngredient>= Vec::new();
        match self.recipe_repository.find_by_id(id).await{
            Ok(recipe) => {
                let ingredient_records = self.recipe_ingredient_repository.find_all_by_recipe(recipe.id).await?;
                for record in &ingredient_records{
                    let stored_ingredient = self.ingredient_repository.find_by_id(record.id).await?;
                    
                    let ingredient = RecipeIngredient{id:record.id,ingredient:stored_ingredient,quantity:record.quantity,unit:record.unit.clone()};
                    ingredients_list.push(ingredient);
                }

                Ok(Recipe{
                    id:recipe.id,
                    name:recipe.name,
                    instructions:recipe.instructions,
                    recipe_ingredients_list:ingredients_list
                })
            }
            Err(sqlx::Error::RowNotFound) => {
                            return Err(sqlx::Error::Protocol(
                                "Recipe does not exist".to_string()
                            ));
                        }
    
            Err(error) => return Err(error)
        }

    }

    pub async fn find_one_by_name(&self, name: String)  -> Result<Recipe, sqlx::Error> {
        if name.trim().is_empty(){
            return Err(sqlx::Error::Protocol(
            "Recipe name cannot be empty".to_string()
        ));
        }

        let mut ingredients_list: Vec<RecipeIngredient>= Vec::new();
        match self.recipe_repository.find_by_name(name.clone()).await{
            Ok(recipe) => {
                let ingredient_records = self.recipe_ingredient_repository.find_all_by_recipe(recipe.id).await?;
                for record in &ingredient_records{
                    let stored_ingredient = self.ingredient_repository.find_by_id(record.id).await?;
                    
                    let ingredient = RecipeIngredient{id:record.id,ingredient:stored_ingredient,quantity:record.quantity,unit:record.unit.clone()};
                    ingredients_list.push(ingredient);
                }

                Ok(Recipe{
                    id:recipe.id,
                    name:recipe.name,
                    instructions:recipe.instructions,
                    recipe_ingredients_list:ingredients_list
                })
            }
            Err(sqlx::Error::RowNotFound) => {
                            return Err(sqlx::Error::Protocol(
                                "Recipe does not exist".to_string()
                            ));
                        }
    
            Err(error) => return Err(error)
        }

    }

    pub async fn find_all(&self) -> Result<Vec<Recipe>, sqlx::Error> {
        let mut recipe_list: Vec<Recipe> = Vec::new();
        match self.recipe_repository.find_all().await{
            Ok(recipes) => {
                for recipe in &recipes {
                    let mut ingredients_list: Vec<RecipeIngredient>= Vec::new();
                    let ingredient_records = self.recipe_ingredient_repository.find_all_by_recipe(recipe.id).await?;
                    for record in &ingredient_records{
                        let stored_ingredient = self.ingredient_repository.find_by_id(record.id).await?;
                        
                        let ingredient = RecipeIngredient{id:record.id,ingredient:stored_ingredient,quantity:record.quantity,unit:record.unit.clone()};
                        ingredients_list.push(ingredient);
                    }
                    recipe_list.push(Recipe{
                        id:recipe.id,
                        name:recipe.name.clone(),
                        instructions:recipe.instructions.clone(),
                        recipe_ingredients_list:ingredients_list
                    })
                }
                Ok(recipe_list)
            }
            Err(sqlx::Error::RowNotFound) => {
                            return Err(sqlx::Error::Protocol(
                                "Recipe does not exist".to_string()
                            ));
                        }
    
            Err(error) => return Err(error)
        }

    }
    

    /*
    TODO: Right now only the recipe is created/updated/deleted.
        We also need to:
            - receive the ingredients
            - check if they exist
            - create/update/delete the corresponding relationships in recipe_ingredients table
    */
    pub async fn create_recipe(&self, recipe:NewRecipe) -> Result<i32, sqlx::Error> {
        match self.recipe_repository.find_by_name(recipe.name.clone()).await {
            Ok(_) => {
                return Err(sqlx::Error::Protocol(
                    "Recipe already exists".to_string()
                ));
            }    
            Err(sqlx::Error::RowNotFound) => {
                self.recipe_repository.create_one(recipe).await
            }
            Err(error) => return Err(error),
        }
        
    }

    pub async fn update_recipe(&self, recipe:StoredRecipe) -> Result<bool, sqlx::Error> {
        match self.recipe_repository.find_by_id(recipe.id).await {
            Ok(_) => {
                self.recipe_repository.update_one(recipe).await
            }    
            Err(sqlx::Error::RowNotFound) => {
                return Err(sqlx::Error::Protocol(
                    "Recipe does not exist".to_string()
                ));
            }
            Err(error) => return Err(error),
        }
    }

    pub async fn delete_recipe(&self, recipe:StoredRecipe) -> Result<bool, sqlx::Error> {
        match self.recipe_repository.find_by_id(recipe.id).await {
            Ok(_) => {
                self.recipe_repository.delete_one(recipe).await
            }    
            Err(sqlx::Error::RowNotFound) => {
                return Err(sqlx::Error::Protocol(
                    "Recipe does not exist".to_string()
                ));
            }
            Err(error) => return Err(error),
        }
    }

}