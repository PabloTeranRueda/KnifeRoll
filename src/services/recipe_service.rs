use crate::{
    model::{
        dto::recipe_dto::IncomingRecipe,
        ingredient::NewIngredient,
        recipe::{NewRecipe, Recipe, StoredRecipe},
        recipe_ingredient::{NewRecipeIngredient, RecipeIngredient},
    },
    repository::{
        ingredient_repository::IngredientRepository,
        recipe_ingredient_repository::RecipeIngredientRepository,
        recipe_repository::RecipeRepository,
    },
};

pub struct RecipeService {
    recipe_repository: RecipeRepository,
    ingredient_repository: IngredientRepository,
    recipe_ingredient_repository: RecipeIngredientRepository,
}

impl RecipeService {
    pub async fn find_one_by_id(&self, id: i32) -> Result<Recipe, sqlx::Error> {
        let mut ingredients_list: Vec<RecipeIngredient> = Vec::new();
        match self.recipe_repository.find_by_id(id).await {
            Ok(recipe) => {
                let ingredient_records = self
                    .recipe_ingredient_repository
                    .find_all_by_recipe(recipe.id)
                    .await?;
                for record in &ingredient_records {
                    let stored_ingredient =
                        self.ingredient_repository.find_by_id(record.id).await?;

                    let ingredient = RecipeIngredient {
                        id: record.id,
                        ingredient: stored_ingredient,
                        quantity: record.quantity,
                        unit: record.unit.clone(),
                    };
                    ingredients_list.push(ingredient);
                }

                Ok(Recipe {
                    id: recipe.id,
                    name: recipe.name,
                    instructions: recipe.instructions,
                    recipe_ingredients_list: ingredients_list,
                })
            }
            Err(sqlx::Error::RowNotFound) => {
                return Err(sqlx::Error::Protocol("Recipe does not exist".to_string()));
            }

            Err(error) => return Err(error),
        }
    }

    pub async fn find_one_by_name(&self, name: String) -> Result<Recipe, sqlx::Error> {
        if name.trim().is_empty() {
            return Err(sqlx::Error::Protocol(
                "Recipe name cannot be empty".to_string(),
            ));
        }

        let mut ingredients_list: Vec<RecipeIngredient> = Vec::new();
        match self.recipe_repository.find_by_name(name.clone()).await {
            Ok(recipe) => {
                let ingredient_records = self
                    .recipe_ingredient_repository
                    .find_all_by_recipe(recipe.id)
                    .await?;
                for record in &ingredient_records {
                    let stored_ingredient =
                        self.ingredient_repository.find_by_id(record.id).await?;

                    let ingredient = RecipeIngredient {
                        id: record.id,
                        ingredient: stored_ingredient,
                        quantity: record.quantity,
                        unit: record.unit.clone(),
                    };
                    ingredients_list.push(ingredient);
                }

                Ok(Recipe {
                    id: recipe.id,
                    name: recipe.name,
                    instructions: recipe.instructions,
                    recipe_ingredients_list: ingredients_list,
                })
            }
            Err(sqlx::Error::RowNotFound) => {
                return Err(sqlx::Error::Protocol("Recipe does not exist".to_string()));
            }

            Err(error) => return Err(error),
        }
    }

    pub async fn find_all(&self) -> Result<Vec<Recipe>, sqlx::Error> {
        let mut recipe_list: Vec<Recipe> = Vec::new();
        match self.recipe_repository.find_all().await {
            Ok(recipes) => {
                for recipe in &recipes {
                    let mut ingredients_list: Vec<RecipeIngredient> = Vec::new();
                    let ingredient_records = self
                        .recipe_ingredient_repository
                        .find_all_by_recipe(recipe.id)
                        .await?;
                    for record in &ingredient_records {
                        let stored_ingredient =
                            self.ingredient_repository.find_by_id(record.id).await?;

                        let ingredient = RecipeIngredient {
                            id: record.id,
                            ingredient: stored_ingredient,
                            quantity: record.quantity,
                            unit: record.unit.clone(),
                        };
                        ingredients_list.push(ingredient);
                    }
                    recipe_list.push(Recipe {
                        id: recipe.id,
                        name: recipe.name.clone(),
                        instructions: recipe.instructions.clone(),
                        recipe_ingredients_list: ingredients_list,
                    })
                }
                Ok(recipe_list)
            }
            Err(sqlx::Error::RowNotFound) => {
                return Err(sqlx::Error::Protocol("Recipe does not exist".to_string()));
            }

            Err(error) => return Err(error),
        }
    }

    pub async fn create(&self, recipe: IncomingRecipe) -> Result<Recipe, sqlx::Error> {
        let result: i32;
        // Check if recipe exists
        match self
            .recipe_repository
            .find_by_name(recipe.name.clone())
            .await
        {
            Ok(_) => {
                //Recipe already exists
                return Err(sqlx::Error::Protocol("Recipe already exists".to_string()));
            }
            Err(sqlx::Error::RowNotFound) => {
                result = self.recipe_repository.create_one(recipe).await?;
            }
            Err(error) => return Err(error),
        }

        Ok(self.find_one_by_id(result).await?)
    }

    pub async fn update(&self, id: i32, recipe: IncomingRecipe) -> Result<Recipe, sqlx::Error> {
        let result: i32;
        // Check if recipe exists
        match self.recipe_repository.find_by_id(id).await {
            Ok(_) => {
                result = self.recipe_repository.update_one(id, recipe).await?;
            }
            Err(sqlx::Error::RowNotFound) => {
                return Err(sqlx::Error::RowNotFound);
            }
            Err(error) => return Err(error),
        }

        Ok(self.find_one_by_id(result).await?)
    }

    pub async fn delete(&self, recipe: String) -> Result<Recipe, sqlx::Error> {
        // Check if recipe exists
        match self.find_one_by_name(recipe.clone()).await {
            Ok(existing_recipe) => {
                //Delete existing recipe-ingredient relationships
                self.recipe_ingredient_repository
                    .delete_all_by_recipe(existing_recipe.id)
                    .await?;

                // Delete recipe
                let deletion = self
                    .recipe_repository
                    .delete_one(existing_recipe.id)
                    .await?;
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
