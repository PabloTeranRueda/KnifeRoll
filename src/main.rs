mod enums;
mod model;
mod repository;
mod services;

use model::{product::Product, byproduct::Byproduct};
use enums::byproduct_type_enum::ByproductTypeEnum;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    // Your application initialization
    Ok(())
}
