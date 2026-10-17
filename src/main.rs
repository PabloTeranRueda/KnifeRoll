mod model;
mod enums;

use model::{product::Product, byproduct::Byproduct};
use enums::byproduct_type_enum::ByproductTypeEnum;

fn main() {
    let byproducts = Byproduct::new(ByproductTypeEnum::Ingredients,"Lomos",2);
    let mut product = Product::new("Merluza",2,10,);

    product.append_byproduct(byproducts);

    for item in &product.byproduct_list{
        print!("{}",item.name)
    }
}
