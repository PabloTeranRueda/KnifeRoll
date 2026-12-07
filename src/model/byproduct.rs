use crate::enums::byproduct_type_enum::ByproductTypeEnum;

pub struct Byproduct{
    pub byproduct_type:ByproductTypeEnum,
    pub name:String,
    pub weight:i128,
    pub price:i128,
}

impl Byproduct{
   pub fn  new(byproduct_type:ByproductTypeEnum, name:&str, weight:i128) -> Self {

    Self{
        byproduct_type: byproduct_type,
        name: name.to_string(),
        weight: weight,
        price:0,
    }
   } 
}