use crate::model::{
    dto::recipe_dto::IncomingRecipe,
    recipe::{NewRecipe, StoredRecipe},
};
use sqlx::MySqlPool;

pub struct RecipeRepository {
    pool: MySqlPool,
}

impl RecipeRepository {
    pub async fn find_by_id(&self, id: i32) -> Result<StoredRecipe, sqlx::Error> {
        let recipe = sqlx::query_as!(
            StoredRecipe,
            r#"
                SELECT recipes.id, ingredients.name, recipes.instructions
                FROM recipes
                INNER JOIN ingredients ON recipes.id = ingredients.id
                WHERE recipes.id = ?
            "#,
            id
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(recipe)
    }

    pub async fn find_by_name(&self, name: String) -> Result<StoredRecipe, sqlx::Error> {
        let recipe = sqlx::query_as!(
            StoredRecipe,
            r#"
                SELECT recipes.id, ingredients.name, recipes.instructions
                FROM recipes
                INNER JOIN ingredients ON recipes.id = ingredients.id
                WHERE ingredients.name = ?
            "#,
            name
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(recipe)
    }

    pub async fn find_all(&self) -> Result<Vec<StoredRecipe>, sqlx::Error> {
        let recipes = sqlx::query_as!(
            StoredRecipe,
            r#"
                SELECT recipes.id, ingredients.name, recipes.instructions
                FROM recipes
                INNER JOIN ingredients ON recipes.id = ingredients.id
            "#
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(recipes)
    }

    pub async fn create_one(&self, recipe: IncomingRecipe) -> Result<i32, sqlx::Error> {
        let mut tx = self.pool.begin().await?;

        // Create the recipe as ingredient
        let recipe_as_ingredient_result = sqlx::query!(
            r#"
                INSERT INTO ingredients (name, type)
                VALUES (?, "RECIPE")
            "#,
            &recipe.name,
        )
        .execute(&mut *tx)
        .await?
        .last_insert_id() as i32;

        // Create the recipe in recipes table
        sqlx::query!(
            r#"
                INSERT INTO recipes (id, instructions)
                VALUES (?, ?)
            "#,
            recipe_as_ingredient_result,
            &recipe.instructions
        )
        .execute(&mut *tx)
        .await?;

        // Create recipes-ingredients relationships
        for relation_row in recipe.recipe_ingredients_list {
            // Check if ingredient exists or raise error
            let ingredient_type: String = relation_row.ingredient.ingredient_type.clone().into();
            match sqlx::query!(
                r#"
                    SELECT id
                    FROM ingredients
                    WHERE name = ? AND type = ?
                "#,
                &relation_row.ingredient.name,
                ingredient_type
            )
            .fetch_optional(&mut *tx)
            .await?
            {
                Some(ingredient_record) => {
                    // Ingredient exists. Create relationship
                    sqlx::query!(
                                r#"
                                    INSERT INTO recipes_ingredients (recipe_id, ingredient_id, quantity, unit)
                                    VALUES (?, ?, ?, ?)
                                "#,
                                recipe_as_ingredient_result,
                                ingredient_record.id,
                                relation_row.quantity,
                                relation_row.unit
                            )
                            .execute(&mut *tx)
                            .await?;
                }
                None => {
                    // Item does not exist
                    return Err(sqlx::Error::RowNotFound);
                }
            }
        }

        tx.commit().await?;

        Ok(recipe_as_ingredient_result)
    }

    pub async fn update_one(&self, recipe: StoredRecipe) -> Result<bool, sqlx::Error> {
        let result = sqlx::query!(
            r#"
                UPDATE recipes
                SET name = ?, instructions = ?
                WHERE id = ?
            "#,
            recipe.name,
            recipe.instructions,
            recipe.id
        )
        .execute(&self.pool)
        .await?;

        Ok(result.rows_affected() == 1)
    }

    pub async fn delete_one(&self, recipe_id: i32) -> Result<bool, sqlx::Error> {
        let result = sqlx::query!(
            r#"
                DELETE FROM recipes
                WHERE id = ?
            "#,
            recipe_id
        )
        .execute(&self.pool)
        .await?;

        Ok(result.rows_affected() == 1)
    }
}
