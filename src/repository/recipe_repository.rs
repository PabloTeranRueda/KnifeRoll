use crate::model::recipe::{NewRecipe, StoredRecipe};
use sqlx::MySqlPool;

pub struct RecipeRepository {
    pool: MySqlPool,
}

impl RecipeRepository {

    pub async fn find_by_id(&self,id:i32) -> Result<StoredRecipe, sqlx::Error> {
        let recipe = sqlx::query_as!(
            StoredRecipe,
            r#"
                SELECT id, name, instructions
                FROM recipes
                WHERE id = ?
            "#,id
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(recipe)
    }

    pub async fn find_by_name(&self,name:String) -> Result<StoredRecipe, sqlx::Error> {
        let recipe = sqlx::query_as!(
            StoredRecipe,
            r#"
                SELECT id, name, instructions
                FROM recipes
                WHERE name = ?
            "#,name
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(recipe)
    }

    pub async fn find_all(&self) -> Result<Vec<StoredRecipe>, sqlx::Error> {
        let recipes = sqlx::query_as!(
            StoredRecipe,
            "SELECT id, name, instructions FROM recipes"
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(recipes)
    }

    pub async fn create_one(&self, recipe:NewRecipe) -> Result<i32, sqlx::Error> {
            // TODO: This should go to service layer
        // match self.find_by_name(name.clone()).await {
        //     Ok(_) => {
        //         return Err(sqlx::Error::Protocol(
        //             "Recipe already exists".to_string()
        //         ));
        //     }    
        //     Err(sqlx::Error::RowNotFound) => {
        //         // Recipe doesn't exist; continue with INSERT
        //     }
        //     Err(error) => return Err(error),
        // }

        let result = sqlx::query!(
            r#"
                INSERT INTO recipes (name, instructions)
                VALUES (?, ?)
            "#,
            recipe.name,
            recipe.instructions
        )
        .execute(&self.pool)
        .await?;

        Ok(result.last_insert_id() as i32)
    }

    pub async fn update_one(&self, recipe:StoredRecipe) -> Result<bool, sqlx::Error> {
            // TODO: This should go to service layer
        // match self.find_by_id(id).await {
        //     Ok(_) => {
        //     // Recipe exists; continue with UPDATE
        //     }    
        //     Err(sqlx::Error::RowNotFound) => {
        //         return Err(sqlx::Error::Protocol(
        //             "Recipe does not exist".to_string()
        //         ));
        //     }
        //     Err(error) => return Err(error),
        // }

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
    
    pub async fn delete_one(&self, recipe:StoredRecipe) -> Result<bool, sqlx::Error> {
            // TODO: This should go to service layer
        // match self.find_by_id(id).await {
        //     Ok(_) => {
        //     // Recipe exists; continue with DELETE
        //     }    
        //     Err(sqlx::Error::RowNotFound) => {
        //         return Err(sqlx::Error::Protocol(
        //             "Recipe does not exist".to_string()
        //         ));
        //     }
        //     Err(error) => return Err(error),
        // }

        let result = sqlx::query!(
            r#"
                DELETE FROM recipes
                WHERE id = ?
            "#,
            recipe.id
        )
        .execute(&self.pool)
        .await?;

        Ok(result.rows_affected() == 1)
    }

}