use crate::model::ingredient::{NewIngredient, RawStoredIngredient, StoredIngredient};
use crate::enums::ingredient_type_enum::{IngredientTypeEnum};
use sqlx::MySqlPool;

pub struct IngredientRepository {
    pool: MySqlPool,
}

impl IngredientRepository {

    pub async fn find_by_id(&self,id:i32) -> Result<StoredIngredient, sqlx::Error> {
        let row = sqlx::query_as!(
            RawStoredIngredient,
            r#"
                SELECT id, name, type AS ingredient_type
                FROM ingredients
                WHERE id = ?
            "#,id
        )
        .fetch_one(&self.pool)
        .await?;

        let ingredient_type = IngredientTypeEnum::try_from(row.ingredient_type)
                .map_err(|e| {
                    sqlx::Error::Decode(Box::new(
                        std::io::Error::new(std::io::ErrorKind::InvalidData, e)
                    ))
                })?;

            Ok(StoredIngredient {
                id: row.id,
                name: row.name,
                ingredient_type,
            })
    }

    pub async fn find_by_name(&self,name:String) -> Result<StoredIngredient, sqlx::Error> {
        let row = sqlx::query_as!(
            RawStoredIngredient,
            r#"
                SELECT id, name, type AS ingredient_type
                FROM ingredients
                WHERE name = ?
            "#,name
        )
        .fetch_one(&self.pool)
        .await?;

        let ingredient_type = IngredientTypeEnum::try_from(row.ingredient_type)
                .map_err(|e| {
                    sqlx::Error::Decode(Box::new(
                        std::io::Error::new(std::io::ErrorKind::InvalidData, e)
                    ))
                })?;

            Ok(StoredIngredient {
                id: row.id,
                name: row.name,
                ingredient_type,
            })
    }

    pub async fn find_all(&self) -> Result<Vec<StoredIngredient>, sqlx::Error> {
        let rows = sqlx::query!(
            r#"
            SELECT
                id,
                name,
                type AS ingredient_type
            FROM ingredients
            "#
        )
        .fetch_all(&self.pool)
        .await?;

        let ingredients = rows
            .into_iter()
            .map(|row| {
                let ingredient_type = IngredientTypeEnum::try_from(row.ingredient_type)
                    .map_err(|e| {
                        sqlx::Error::Decode(Box::new(
                            std::io::Error::new(std::io::ErrorKind::InvalidData, e)
                        ))
                    })?;

                Ok(StoredIngredient {
                    id: row.id,
                    name: row.name,
                    ingredient_type,
                })
            })
            .collect::<Result<Vec<StoredIngredient>, sqlx::Error>>()?;

        Ok(ingredients)
    }

    pub async fn create_one(&self, ingredient:NewIngredient) -> Result<i32, sqlx::Error> {
            // TODO: This should go to service layer
        // match self.find_by_name(ingredient.name.clone()).await {
        //     Ok(_) => {
        //         return Err(sqlx::Error::Protocol(
        //             "Ingredient already exists".to_string()
        //         ));
        //     }    
        //     Err(sqlx::Error::RowNotFound) => {
        //         // Ingredient doesn't exist; continue with INSERT
        //     }
        //     Err(error) => return Err(error),
        // }

        let ingredient_type:String = ingredient.ingredient_type.into();

        let result = sqlx::query!(
            r#"
                INSERT INTO ingredients (name, type)
                VALUES (?, ?)
            "#,
            ingredient.name,
            ingredient_type
        )
        .execute(&self.pool)
        .await?;

        Ok(result.last_insert_id() as i32)
    }

    pub async fn update_one(&self, ingredient:StoredIngredient) -> Result<bool, sqlx::Error> {
            // TODO: This should go to service layer
        // match self.find_by_id(id).await {
        //     Ok(_) => {
        //     // Ingredient exists; continue with UPDATE
        //     }    
        //     Err(sqlx::Error::RowNotFound) => {
        //         return Err(sqlx::Error::Protocol(
        //             "Ingredient does not exist".to_string()
        //         ));
        //     }
        //     Err(error) => return Err(error),
        // }

        let ingredient_type:String = ingredient.ingredient_type.into();

        let result = sqlx::query!(
            r#"
                UPDATE ingredients
                SET name = ?
                WHERE id = ?
            "#,
            ingredient.name,
            ingredient_type
        )
        .execute(&self.pool)
        .await?;

        Ok(result.rows_affected() == 1)
    }
    
    pub async fn delete_one(&self, ingredient:StoredIngredient) -> Result<bool, sqlx::Error> {
            // TODO: This should go to service layer
        // match self.find_by_id(id).await {
        //     Ok(_) => {
        //     // Ingredient exists; continue with DELETE
        //     }    
        //     Err(sqlx::Error::RowNotFound) => {
        //         return Err(sqlx::Error::Protocol(
        //             "Ingredient does not exist".to_string()
        //         ));
        //     }
        //     Err(error) => return Err(error),
        // }

        let result = sqlx::query!(
            r#"
                DELETE FROM ingredients
                WHERE id = ?
            "#,
            ingredient.id
        )
        .execute(&self.pool)
        .await?;

        Ok(result.rows_affected() == 1)
    }

}