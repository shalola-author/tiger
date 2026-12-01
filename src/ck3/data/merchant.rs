use crate::block::{BV, Block};
use crate::ck3::modif::ModifKinds;
use crate::context::ScopeContext;
use crate::db::{Db, DbKind};
use crate::everything::Everything;
use crate::item::{Item, ItemLoader};
use crate::modif::validate_modifs;
use crate::scopes::Scopes;
use crate::token::Token;
use crate::tooltipped::Tooltipped;
use crate::validate::validate_color;
use crate::validator::Validator;

#[derive(Clone, Debug)]
pub struct MerchantCompany {}

inventory::submit! {
    ItemLoader::Normal(Item::MerchantCompany, MerchantCompany::add)
}

impl MerchantCompany {
    pub fn add(db: &mut Db, key: Token, block: Block) {
        db.add(Item::MerchantCompany, key, block, Box::new(Self {}));
    }
}

impl DbKind for MerchantCompany {
    fn validate(&self, key: &Token, block: &Block, data: &Everything) {
        let mut vd = Validator::new(block, data);
        let mut sc = ScopeContext::new(Scopes::MerchantCompany, key);

        let loca = format!("merchant_company_{key}");
        data.verify_exists_implied(Item::Localization, &loca, key);
        let loca = format!("merchant_company_{key}_desc");
        data.verify_exists_implied(Item::Localization, &loca, key);

        vd.field_choice("specialization", &["caravaneer", "creditor", "artisan"]);
        vd.field_item("traits", Item::Trait);
        vd.field_item("owned_trade_post", Item::TradePost);
        vd.field_item("trade_route", Item::TradeRoute);
        vd.field_item("trade_monopoly", Item::TradeMonopoly);
        vd.field_item("trade_league", Item::TradeLeague);

        vd.multi_field_validated_block("owned_trade_post", |block, data| {
            let mut vd = Validator::new(block, data);
            vd.field_item("district", Item::TradePost);
            vd.field_item("owner", Item::Character);
        });

        vd.multi_field_validated_block("trade_route", |block, data| {
            let mut vd = Validator::new(block, data);
            let mut sc = ScopeContext::new(Scopes::TradeRoute, key);
            vd.field_item("destination", Item::TradeMarket);
            vd.field_item("trade_good_type", Item::TradeGoodType);
            vd.field_item("trader", Item::Character);
            vd.field_bool("is_commission_route");
            vd.field_bool("is_profit_route");
            vd.field_bool("is_distribution_route");
        });

        vd.multi_field_validated_block("trade_monopoly", |block, data| {
            let mut vd = Validator::new(block, data);
            let mut sc = ScopeContext::new(Scopes::TradeMonopoly, key);
            vd.field_item("trade_market", Item::TradeMarket);
            vd.field_item("trade_good_category", Item::TradeGoodCategory);
            vd.field_bool("is_complete");
            vd.field_bool("is_exploitative");
        });

        vd.field_item("head", Item::Character);
        vd.field_item("founder", Item::Character);
        vd.field_item("patron_contract", Item::Scheme);
        vd.field_item("trade_opportunity_contract", Item::Scheme);

        vd.field_validated_block("government_modifier", |block, data| {
            let mut vd = Validator::new(block, data);
            validate_modifs(block, data, ModifKinds::Character, vd);
        });
    }
}

#[derive(Clone, Debug)]
pub struct TradePost {}

inventory::submit! {
    ItemLoader::Normal(Item::TradePost, TradePost::add)
}

impl TradePost {
    pub fn add(db: &mut Db, key: Token, block: Block) {
        db.add(Item::TradePost, key, block, Box::new(Self {}));
    }
}

impl DbKind for TradePost {
    fn validate(&self, key: &Token, block: &Block, data: &Everything) {
        let mut vd = Validator::new(block, data);

        let loca = format!("trade_post_{key}");
        data.verify_exists_implied(Item::Localization, &loca, key);

        vd.field_item("district", Item::DomicileBuilding);
        vd.field_item("owner", Item::Character);
        vd.field_item("market", Item::TradeMarket);
        vd.field_item("province", Item::Province);
    }
}

#[derive(Clone, Debug)]
pub struct TradeRoute {}

inventory::submit! {
    ItemLoader::Normal(Item::TradeRoute, TradeRoute::add)
}

impl TradeRoute {
    pub fn add(db: &mut Db, key: Token, block: Block) {
        db.add(Item::TradeRoute, key, block, Box::new(Self {}));
    }
}

impl DbKind for TradeRoute {
    fn validate(&self, key: &Token, block: &Block, data: &Everything) {
        let mut vd = Validator::new(block, data);
        let mut sc = ScopeContext::new(Scopes::TradeRoute, key);

        let loca = format!("trade_route_{key}");
        data.verify_exists_implied(Item::Localization, &loca, key);

        vd.field_item("destination", Item::TradeMarket);
        vd.field_item("origin", Item::TradeMarket);
        vd.field_item("trade_good_type", Item::TradeGoodType);
        vd.field_item("trader", Item::Character);
        vd.field_item("merchant_company", Item::MerchantCompany);
        vd.field_bool("is_commission_route");
        vd.field_bool("is_profit_route");
        vd.field_bool("is_distribution_route");
        vd.field_validated_block_sc("route_length", &mut sc, |block, data, sc| {
            let mut vd = Validator::new(block, data);
            vd.field_integer("province");
            vd.field_integer("value");
        });

        vd.multi_field_validated_block("road_on_route", |block, data| {
            let mut vd = Validator::new(block, data);
            vd.field_item("road", Item::Road);
        });

        vd.multi_field_validated_block("trade_market_on_route", |block, data| {
            let mut vd = Validator::new(block, data);
            vd.field_item("market", Item::TradeMarket);
        });

        vd.multi_field_validated_block("traded_good", |block, data| {
            let mut vd = Validator::new(block, data);
            vd.field_item("trade_good_type", Item::TradeGoodType);
        });
    }
}

#[derive(Clone, Debug)]
pub struct TradeGoodType {}

inventory::submit! {
    ItemLoader::Normal(Item::TradeGoodType, TradeGoodType::add)
}

impl TradeGoodType {
    pub fn add(db: &mut Db, key: Token, block: Block) {
        db.add(Item::TradeGoodType, key, block, Box::new(Self {}));
    }
}

impl DbKind for TradeGoodType {
    fn validate(&self, key: &Token, block: &Block, data: &Everything) {
        let mut vd = Validator::new(block, data);
        let mut sc = ScopeContext::new(Scopes::TradeGoodType, key);

        let loca = format!("trade_good_{key}");
        data.verify_exists_implied(Item::Localization, &loca, key);
        let loca = format!("trade_good_{key}_desc");
        data.verify_exists_implied(Item::Localization, &loca, key);

        vd.field_item("category", Item::TradeGoodCategory);
        vd.field_item("icon", Item::File);
        vd.field_item("map_icon", Item::File);
        vd.field_item("production_building", Item::Building);
        vd.field_bool("is_luxury");
        vd.field_bool("is_food");
        vd.field_bool("is_military");
        vd.field_bool("is_manufactured");

        vd.field_item("base_price", Item::Define);
        vd.field_item("price_variation", Item::Define);
        vd.field_item("transport_cost", Item::Define);

        vd.field_validated_block_sc("production_modifier", &mut sc, |block, data, sc| {
            let mut vd = Validator::new(block, data);
            validate_modifs(block, data, ModifKinds::Province.union(ModifKinds::County), vd);
        });

        vd.field_validated_block_sc("price_modifier", &mut sc, |block, data, sc| {
            let mut vd = Validator::new(block, data);
            validate_modifs(block, data, ModifKinds::Character.union(ModifKinds::TradeMarket), vd);
        });
    }
}

#[derive(Clone, Debug)]
pub struct TradeGoodCategory {}

inventory::submit! {
    ItemLoader::Normal(Item::TradeGoodCategory, TradeGoodCategory::add)
}

impl TradeGoodCategory {
    pub fn add(db: &mut Db, key: Token, block: Block) {
        db.add(Item::TradeGoodCategory, key, block, Box::new(Self {}));
    }
}

impl DbKind for TradeGoodCategory {
    fn validate(&self, key: &Token, block: &Block, data: &Everything) {
        let mut vd = Validator::new(block, data);
        let mut sc = ScopeContext::new(Scopes::TradeGoodCategory, key);

        let loca = format!("trade_category_{key}");
        data.verify_exists_implied(Item::Localization, &loca, key);
        let loca = format!("trade_category_{key}_desc");
        data.verify_exists_implied(Item::Localization, &loca, key);

        // Fields from 00_trade_good_categories.txt (optional)
        vd.field_bool("is_luxury");
        vd.field_bool("is_food");
        vd.field_bool("is_military");
        vd.field_bool("is_manufactured");

        vd.field_block("trade_goods");

        // Fields from 01_need_type_trade_good_categories.txt (optional)
        vd.field_bool("need");
        vd.field_validated_block("color", validate_color);
        vd.field_numeric("sell_price_mult");
        vd.field_numeric("xp_gain_mult");
        vd.field_numeric("buy_price_mult");

        vd.field_block("per_level_interval");
        vd.field_block("milestone_interval");
        vd.field_block("levels");

        vd.field_validated_block_sc("xp_modifier", &mut sc, |block, data, sc| {
            let mut vd = Validator::new(block, data);
            validate_modifs(block, data, ModifKinds::LandedTitle.union(ModifKinds::TradeRoute), vd);
        });
    }
}

#[derive(Clone, Debug)]
pub struct TradeLeague {}

inventory::submit! {
    ItemLoader::Normal(Item::TradeLeague, TradeLeague::add)
}

impl TradeLeague {
    pub fn add(db: &mut Db, key: Token, block: Block) {
        db.add(Item::TradeLeague, key, block, Box::new(Self {}));
    }
}

impl DbKind for TradeLeague {
    fn validate(&self, key: &Token, block: &Block, data: &Everything) {
        let mut vd = Validator::new(block, data);

        let loca = format!("trade_league_{key}");
        data.verify_exists_implied(Item::Localization, &loca, key);
        let loca = format!("trade_league_{key}_desc");
        data.verify_exists_implied(Item::Localization, &loca, key);

        vd.field_item("leader", Item::Character);
        vd.field_item("patrician_family", Item::PatricianFamily);

        vd.multi_field_validated_block("member", |block, data| {
            let mut vd = Validator::new(block, data);
            vd.field_item("character", Item::Character);
            vd.field_item("patrician_family", Item::PatricianFamily);
        });

        vd.field_validated_block("government_modifier", |block, data| {
            let mut vd = Validator::new(block, data);
            validate_modifs(block, data, ModifKinds::Character, vd);
        });
    }
}

#[derive(Clone, Debug)]
pub struct PatricianFamily {}

inventory::submit! {
    ItemLoader::Normal(Item::PatricianFamily, PatricianFamily::add)
}

impl PatricianFamily {
    pub fn add(db: &mut Db, key: Token, block: Block) {
        db.add(Item::PatricianFamily, key, block, Box::new(Self {}));
    }
}

impl DbKind for PatricianFamily {
    fn validate(&self, key: &Token, block: &Block, data: &Everything) {
        let mut vd = Validator::new(block, data);

        let loca = format!("patrician_family_{key}");
        data.verify_exists_implied(Item::Localization, &loca, key);
        let loca = format!("patrician_family_{key}_desc");
        data.verify_exists_implied(Item::Localization, &loca, key);

        vd.field_item("head", Item::Character);
        vd.field_item("trade_league", Item::TradeLeague);
        vd.field_item("founder", Item::Character);

        vd.multi_field_validated_block("member", |block, data| {
            let mut vd = Validator::new(block, data);
            vd.field_item("character", Item::Character);
        });
    }
}