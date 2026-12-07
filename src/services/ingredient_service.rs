use crate::{model::{dto::ingredient_dto::IncomingIngredient, ingredient::{NewIngredient, StoredIngredient}}, repository::ingredient_repository::IngredientRepository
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
    
    pub async fn create(&self, ingredient:IncomingIngredient) -> Result<StoredIngredient, sqlx::Error> {
        match self.ingredient_repository.find_by_name(ingredient.name.clone()).await {
            Ok(_) => {
                return Err(sqlx::Error::Protocol(
                    "Ingredient already exists".to_string()
                ));
            }    
            Err(sqlx::Error::RowNotFound) => {
                let id = self.ingredient_repository.create_one(NewIngredient { name: (ingredient.name.clone()), ingredient_type: (ingredient.ingredient_type)}).await?;
                self.ingredient_repository.find_by_id(id).await
            }
            Err(error) => return Err(error),
        }
        
    }

    pub async fn update(&self, ingredient:IncomingIngredient) -> Result<StoredIngredient, sqlx::Error> {
        match self.ingredient_repository.find_by_name(ingredient.name.clone()).await {
            Ok(existing_ingredient) => {
                // TODO: Possible conflict with ingredient_type enum because we are creating storedIngredient from string
                let updated_object = StoredIngredient{id:existing_ingredient.id, name:ingredient.name, ingredient_type:ingredient.ingredient_type};
                let update = self.ingredient_repository.update_one(updated_object).await?;
                if update {
                    self.find_one_by_id(existing_ingredient.id).await         
                } else {
                    Err(sqlx::Error::RowNotFound)
                    }

            }    
            Err(sqlx::Error::RowNotFound) => {
                return Err(sqlx::Error::Protocol(
                    "Ingredient does not exist".to_string()
                ));
            }
            Err(error) => return Err(error),
        }
    }

    pub async fn delete(&self, ingredient:IncomingIngredient) -> Result<StoredIngredient, sqlx::Error> {
        match self.ingredient_repository.find_by_name(ingredient.name.clone()).await {
            Ok(existing_ingredient) => {
                let deletion = self.ingredient_repository.delete_one(existing_ingredient.id).await?;
                if deletion {
                    Ok(existing_ingredient)         
                } else {
                    Err(sqlx::Error::RowNotFound)
                    }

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