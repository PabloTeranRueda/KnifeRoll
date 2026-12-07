use crate::{model::{
                dto::recipe_dto::IncomingRecipe,
                ingredient::NewIngredient, 
                recipe::{
                        NewRecipe,
                        Recipe,
                        StoredRecipe
                        },
                recipe_ingredient::{
                        NewRecipeIngredient,
                        RecipeIngredient
                        }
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
    
    pub async fn create(&self, recipe:IncomingRecipe) -> Result<Recipe, sqlx::Error> {
        let id_recipe:i32;
        let mut id_ingredient:i32;
        // Check if recipe exists
        match self.recipe_repository.find_by_name(recipe.name.clone()).await {
            Ok(recipe) => {
                //Recipe already exists
                id_recipe = recipe.id;
            }    
            Err(sqlx::Error::RowNotFound) => {
                id_recipe = self.recipe_repository.create_one(NewRecipe { name: recipe.name, instructions: recipe.instructions}).await?;

            }
            Err(error) => return Err(error),
        }

        for record in recipe.recipe_ingredients_list{
            // Check if all ingredients exist
            match self.ingredient_repository.find_by_name(record.ingredient.name.clone()).await {
                Ok(ingredient) => {
                    // Ingredient already exists
                    id_ingredient = ingredient.id
                }    
                Err(sqlx::Error::RowNotFound) => {
                    id_ingredient = self.ingredient_repository.create_one(
                                                    NewIngredient {
                                                                            name: record.ingredient.name.clone(),
                                                                            ingredient_type: record.ingredient.ingredient_type
                                                                        }
                                                                    ).await?;
                }
                Err(error) => return Err(error),
            }
            // Check if recipe-ingredient relation exist
            match self.recipe_ingredient_repository.find_all_by_recipe_and_ingredient(id_recipe,id_ingredient).await {
                Ok(_) => {
                    // Record already exists
                }    
                Err(sqlx::Error::RowNotFound) => {
                    self.recipe_ingredient_repository.create_one(
                        NewRecipeIngredient{
                                                            recipe_id:id_recipe,
                                                            ingredient_id:id_ingredient,
                                                            quantity:record.quantity, 
                                                            unit:record.unit
                                                        }).await;
                }
                Err(error) => return Err(error),
            }
        }
        Ok(self.find_one_by_id(id_recipe).await?)
    }

    pub async fn update(&self, recipe: IncomingRecipe) -> Result<Recipe, sqlx::Error> {

        let id_recipe:i32;
        let mut id_ingredient:i32;

        // Check if recipe exists
        match self.recipe_repository.find_by_name(recipe.name.clone()).await {
            Ok(existing_recipe) => {
                id_recipe = existing_recipe.id;

                // Update recipe information
                let updated_object = StoredRecipe{id:id_recipe,name:recipe.name,instructions:recipe.instructions};
                let recipe_update = self.recipe_repository.update_one(updated_object).await?;
                if  !recipe_update{return Err(sqlx::Error::RowNotFound);}
            }

            Err(sqlx::Error::RowNotFound) => {
                return Err(sqlx::Error::RowNotFound);
            }

            Err(error) => return Err(error),
        }

        //Delete existing recipe-ingredient relationships
        self.recipe_ingredient_repository
            .delete_all_by_recipe(id_recipe)
            .await?;



        for record in recipe.recipe_ingredients_list{
            // Check if all ingredients exist
            match self.ingredient_repository.find_by_name(record.ingredient.name.clone()).await {
                Ok(ingredient) => {
                    // Ingredient already exists
                    id_ingredient = ingredient.id
                }    
                Err(sqlx::Error::RowNotFound) => {
                    id_ingredient = self.ingredient_repository.create_one(
                                                    NewIngredient {
                                                                            name: record.ingredient.name.clone(),
                                                                            ingredient_type: record.ingredient.ingredient_type
                                                                        }
                                                                    ).await?;
                }
                Err(error) => return Err(error),
            }

            // Insert all relationships
            self.recipe_ingredient_repository.create_one(
                                    NewRecipeIngredient{
                                                                        recipe_id:id_recipe,
                                                                        ingredient_id:id_ingredient,
                                                                        quantity:record.quantity, 
                                                                        unit:record.unit
                                                                    }).await;
        }

        // Return the updated recipe
        Ok(self.find_one_by_id(id_recipe).await?)
    }

    pub async fn delete(&self, recipe:String) -> Result<Recipe, sqlx::Error> {
        // Check if recipe exists
        match self.find_one_by_name(recipe.clone()).await {
            Ok(existing_recipe) => {
                //Delete existing recipe-ingredient relationships
                self.recipe_ingredient_repository
                    .delete_all_by_recipe(existing_recipe.id)
                    .await?;

                // Delete recipe
                let deletion = self.recipe_repository.delete_one(existing_recipe.id).await?;
                if deletion {
                    Ok(existing_recipe)         
                } else {
                    Err(sqlx::Error::RowNotFound)
                    }

            }

            Err(sqlx::Error::RowNotFound) => {
                return Err(sqlx::Error::RowNotFound);
            }

            Err(error) => return Err(error),
        }
    }

}