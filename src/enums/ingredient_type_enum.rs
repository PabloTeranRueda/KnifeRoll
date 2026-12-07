use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum IngredientTypeEnum{
    BASIC,
    RECIPE
}

impl From<IngredientTypeEnum> for String {
    // Converts data into String to insert enum in DB.
    //ENUM -> STRING
    fn from(value: IngredientTypeEnum) -> Self {
        match value {
            IngredientTypeEnum::BASIC => "BASIC".to_string(),
            IngredientTypeEnum::RECIPE => "RECIPE".to_string(),
        }
    }
}

impl TryFrom<String> for IngredientTypeEnum {
    // Converts the retrieved type from DB, which comes as String
    //STRING -> ENUM
    type Error = String;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        match value.as_str() {
            "BASIC" => Ok(IngredientTypeEnum::BASIC),
            "RECIPE" => Ok(IngredientTypeEnum::RECIPE),
            _ => Err(format!("Unknown ingredient type: {}", value)),
        }
    }
}