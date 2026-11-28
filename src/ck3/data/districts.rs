use crate::block::Block;
use crate::db::{Db, DbKind};
use crate::everything::Everything;
use crate::item::{Item, ItemLoader};
use crate::token::Token;
use crate::validator::Validator;

#[derive(Clone, Debug)]
pub struct DistrictType {}

inventory::submit! {
    ItemLoader::Normal(Item::DistrictType, DistrictType::add)
}

impl DistrictType {
    pub fn add(db: &mut Db, key: Token, block: Block) {
        db.add(Item::DistrictType, key, block, Box::new(Self {}));
    }
}

impl DbKind for DistrictType {
    fn validate(&self, key: &Token, block: &Block, data: &Everything) {
        let mut vd = Validator::new(block, data);
        vd.field_list_items("buildings", Item::Building);
    }
}