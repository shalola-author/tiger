use crate::block::Block;
use crate::db::{Db, DbKind};
use crate::everything::Everything;
use crate::item::{Item, ItemLoader};
use crate::token::Token;
use crate::validator::Validator;

#[derive(Clone, Debug)]
pub struct TradeMarketTollLevel {}

inventory::submit! {
    ItemLoader::Normal(Item::TradeMarketTollLevel, TradeMarketTollLevel::add)
}

impl TradeMarketTollLevel {
    pub fn add(db: &mut Db, key: Token, block: Block) {
        db.add(Item::TradeMarketTollLevel, key, block, Box::new(Self {}));
    }
}

impl DbKind for TradeMarketTollLevel {
    fn validate(&self, key: &Token, block: &Block, data: &Everything) {
        let mut vd = Validator::new(block, data);

        data.verify_exists(Item::Localization, key);
        let loca = format!("{key}_desc");
        data.verify_exists_implied(Item::Localization, &loca, key);

        vd.field_numeric("route_owner_toll_rate");
        vd.field_numeric("market_owner_toll_rate");
        vd.field_item("ai_market_owner_desire", Item::Localization);
    }
}