use crate::{model::ingredient::{NewIngredient, StoredIngredient}, 
            repository::ingredient_repository::IngredientRepository
        };

pub struct IngredientService {
    ingredient_repository: IngredientRepository,
}

impl IngredientService {
    pub async fn find_one_by_id(&self, id:i32) -> Result<StoredIngredient, sqlx::Error> {
        self.ingredient_repository.find_by_id(id).await
    }

    pub async fn find_one_by_name(&self, name: String)  -> Result<StoredIngredient, sqlx::Error> {
        if name.trim().is_empty(){
            return Err(sqlx::Error::Protocol(
            "Ingredient name cannot be empty".to_string()
        ));
        }

        self.ingredient_repository.find_by_name(name.clone()).await
    }

    pub async fn find_all(&self) -> Result<Vec<StoredIngredient>, sqlx::Error> {
        self.ingredient_repository.find_all().await
    }
    
    pub async fn create_recipe(&self, ingredient:NewIngredient) -> Result<i32, sqlx::Error> {
        match self.ingredient_repository.find_by_name(ingredient.name.clone()).await {
            Ok(_) => {
                return Err(sqlx::Error::Protocol(
                    "Ingredient already exists".to_string()
                ));
            }    
            Err(sqlx::Error::RowNotFound) => {
                self.ingredient_repository.create_one(ingredient).await
            }
            Err(error) => return Err(error),
        }
        
    }

    pub async fn update_recipe(&self, ingredient:StoredIngredient) -> Result<bool, sqlx::Error> {
        match self.ingredient_repository.find_by_id(ingredient.id).await {
            Ok(_) => {
                self.ingredient_repository.update_one(ingredient).await
            }    
            Err(sqlx::Error::RowNotFound) => {
                return Err(sqlx::Error::Protocol(
                    "Ingredient does not exist".to_string()
                ));
            }
            Err(error) => return Err(error),
        }
    }

    pub async fn delete_recipe(&self, ingredient:StoredIngredient) -> Result<bool, sqlx::Error> {
        match self.ingredient_repository.find_by_id(ingredient.id).await {
            Ok(_) => {
                self.ingredient_repository.delete_one(ingredient).await
            }    
            Err(sqlx::Error::RowNotFound) => {
                return Err(sqlx::Error::Protocol(
                    "Ingredient does not exist".to_string()
                ));
            }
            Err(error) => return Err(error),
        }
    }

}