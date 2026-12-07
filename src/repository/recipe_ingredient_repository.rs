use crate::model::recipe_ingredient::{StoredRecipeIngredient,NewRecipeIngredient};
use crate::model::recipe::{StoredRecipe};
use crate::model::ingredient::{StoredIngredient};
use sqlx::MySqlPool;

pub struct RecipeIngredientRepository {
    pool: MySqlPool,
}

impl RecipeIngredientRepository {

    pub async fn find_by_id(&self,id:i32) -> Result<StoredRecipeIngredient, sqlx::Error> {
        let recipeingredient = sqlx::query_as!(
            StoredRecipeIngredient,
            r#"
                SELECT id, recipe_id, ingredient_id, quantity, unit
                FROM recipes_ingredients
                WHERE id = ?
            "#,id
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(recipeingredient)
    }

    pub async fn find_all(&self) -> Result<Vec<StoredRecipeIngredient>, sqlx::Error> {
        let recipeingredients = sqlx::query_as!(
            StoredRecipeIngredient,
            "SELECT id, recipe_id, ingredient_id, quantity, unit FROM recipes_ingredients"
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(recipeingredients)
    }

    pub async fn find_all_by_recipe(&self,id:i32) -> Result<Vec<StoredRecipeIngredient>, sqlx::Error> {
        let recipeingredients = sqlx::query_as!(
            StoredRecipeIngredient,
            r#"
                SELECT id, recipe_id, ingredient_id, quantity, unit
                FROM recipes_ingredients
                WHERE recipe_id = ?
            "#, id
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(recipeingredients)
    }

    pub async fn find_all_by_ingredient(&self,id:i32) -> Result<Vec<StoredRecipeIngredient>, sqlx::Error> {
        let recipeingredients = sqlx::query_as!(
            StoredRecipeIngredient,
            r#"
                SELECT id, recipe_id, ingredient_id, quantity, unit
                FROM recipes_ingredients
                WHERE ingredient_id = ?
            "#, id
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(recipeingredients)
    }

    pub async fn find_all_by_recipe_and_ingredient(&self,id_recipe:i32,id_ingredient:i32) -> Result<Vec<StoredRecipeIngredient>, sqlx::Error> {
        let recipeingredients = sqlx::query_as!(
            StoredRecipeIngredient,
            r#"
                SELECT id, recipe_id, ingredient_id, quantity, unit
                FROM recipes_ingredients
                WHERE recipe_id = ? and ingredient_id = ?
            "#, id_recipe, id_ingredient
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(recipeingredients)
    }

    pub async fn create_one(&self, recipe_ingredient_relation:NewRecipeIngredient) -> Result<i32, sqlx::Error> {

        let result = sqlx::query!(
            r#"
                INSERT INTO recipes_ingredients (recipe_id, ingredient_id, quantity, unit)
                VALUES (?, ?, ?, ?)
            "#,
            recipe_ingredient_relation.recipe_id,
            recipe_ingredient_relation.ingredient_id,
            recipe_ingredient_relation.quantity,
            recipe_ingredient_relation.unit
        )
        .execute(&self.pool)
        .await?;

        Ok(result.last_insert_id() as i32)
    }

    pub async fn update_one(&self, recipe_ingredient_relation:StoredRecipeIngredient) -> Result<bool, sqlx::Error> {

        let result = sqlx::query!(
            r#"
                UPDATE recipes_ingredients
                SET recipe_id = ?, ingredient_id = ?, quantity = ?, unit = ?
                WHERE id = ?
            "#,
            recipe_ingredient_relation.recipe_id,
            recipe_ingredient_relation.ingredient_id,
            recipe_ingredient_relation.quantity,
            recipe_ingredient_relation.unit,
            recipe_ingredient_relation.id
        )
        .execute(&self.pool)
        .await?;

        Ok(result.rows_affected() == 1)
    }
    
    pub async fn delete_one(&self, recipe_ingredient_relation:i32) -> Result<bool, sqlx::Error> {

        let result = sqlx::query!(
            r#"
                DELETE FROM recipes_ingredients
                WHERE id = ?
            "#,
            recipe_ingredient_relation
        )
        .execute(&self.pool)
        .await?;

        Ok(result.rows_affected() == 1)
    }

    pub async fn delete_all_by_recipe(&self, recipe_id:i32) -> Result<(), sqlx::Error> {

        sqlx::query!(
            "DELETE FROM recipes_ingredients WHERE recipe_id = ?",
            recipe_id
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn delete_all_by_ingredient(&self, ingredient_id:i32) -> Result<(), sqlx::Error> {

        sqlx::query!(
            "DELETE FROM recipes_ingredients WHERE ingredient_id = ?",
            ingredient_id
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

}