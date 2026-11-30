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
use crate::validator::Validator;

#[derive(Clone, Debug)]
pub struct TradeMarket {}

inventory::submit! {
    ItemLoader::Normal(Item::TradeMarket, TradeMarket::add)
}

impl TradeMarket {
    pub fn add(db: &mut Db, key: Token, block: Block) {
        db.add(Item::TradeMarket, key, block, Box::new(Self {}));
    }
}

impl DbKind for TradeMarket {
    fn validate(&self, key: &Token, block: &Block, data: &Everything) {
        let mut vd = Validator::new(block, data);
        let mut sc = ScopeContext::new(Scopes::TradeMarket, key);

        let loca = format!("trade_market_{key}");
        data.verify_exists_implied(Item::Localization, &loca, key);
        let loca = format!("trade_market_{key}_desc");
        data.verify_exists_implied(Item::Localization, &loca, key);

        vd.field_item("title", Item::Title);
        vd.field_item("province", Item::Province);
        vd.field_item("holder", Item::Character);

        vd.multi_field_validated_block("trade_post", |block, data| {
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
            vd.field_item("trade_good_category", Item::TradeGoodCategory);
            vd.field_bool("is_complete");
            vd.field_bool("is_exploitative");
            vd.field_item("owner", Item::Character);
        });

        vd.field_validated_block("need", |block, data| {
            let mut vd = Validator::new(block, data);
            let mut sc = ScopeContext::new(Scopes::TradeGoodCategory, key);
            vd.field_item("trade_good_category", Item::TradeGoodCategory);
            vd.field_item("trade_good_type", Item::TradeGoodType);
            vd.field_script_value("need", &mut sc);
            vd.field_script_value("production", &mut sc);
            vd.field_script_value("surplus", &mut sc);
        });

        vd.field_validated_block("production", |block, data| {
            let mut vd = Validator::new(block, data);
            let mut sc = ScopeContext::new(Scopes::TradeGoodCategory, key);
            vd.field_item("trade_good_category", Item::TradeGoodCategory);
            vd.field_item("trade_good_type", Item::TradeGoodType);
            vd.field_script_value("production", &mut sc);
        });

        vd.field_validated_block("government_modifier", |block, data| {
            let mut vd = Validator::new(block, data);
            validate_modifs(block, data, ModifKinds::TradeMarket, vd);
        });
    }
}

#[derive(Clone, Debug)]
pub struct TradeMonopoly {}

inventory::submit! {
    ItemLoader::Normal(Item::TradeMonopoly, TradeMonopoly::add)
}

impl TradeMonopoly {
    pub fn add(db: &mut Db, key: Token, block: Block) {
        db.add(Item::TradeMonopoly, key, block, Box::new(Self {}));
    }
}

impl DbKind for TradeMonopoly {
    fn validate(&self, key: &Token, block: &Block, data: &Everything) {
        let mut vd = Validator::new(block, data);
        let mut sc = ScopeContext::new(Scopes::TradeMonopoly, key);

        let loca = format!("trade_monopoly_{key}");
        data.verify_exists_implied(Item::Localization, &loca, key);

        vd.field_item("trade_market", Item::TradeMarket);
        vd.field_item("trade_good_category", Item::TradeGoodCategory);
        vd.field_bool("is_complete");
        vd.field_bool("is_exploitative");
        vd.field_item("character_owner", Item::Character);
        vd.field_item("confederation_owner", Item::ConfederationType);
        vd.field_item("title_owner", Item::Title);

        vd.field_validated_block_sc("modifier", &mut sc, |block, data, sc| {
            let mut vd = Validator::new(block, data);
            validate_modifs(block, data, ModifKinds::TradeMonopoly.union(ModifKinds::TradeMarket), vd);
        });
    }
}

#[derive(Clone, Debug)]
pub struct TradeTaskType {}

inventory::submit! {
    ItemLoader::Normal(Item::TradeTaskType, TradeTaskType::add)
}

impl TradeTaskType {
    pub fn add(db: &mut Db, key: Token, block: Block) {
        db.add(Item::TradeTaskType, key, block, Box::new(Self {}));
    }
}

impl DbKind for TradeTaskType {
    fn validate(&self, key: &Token, block: &Block, data: &Everything) {
        let mut vd = Validator::new(block, data);

        let loca = format!("trade_task_{key}");
        data.verify_exists_implied(Item::Localization, &loca, key);

        vd.field_item("trade_market", Item::TradeMarket);
        vd.field_item("trade_good_category", Item::TradeGoodCategory);
        vd.field_item("trade_good_type", Item::TradeGoodType);
        vd.field_item("character", Item::Character);
    }
}

#[derive(Clone, Debug)]
pub struct Mansion {}

inventory::submit! {
    ItemLoader::Normal(Item::Mansion, Mansion::add)
}

impl Mansion {
    pub fn add(db: &mut Db, key: Token, block: Block) {
        db.add(Item::Mansion, key, block, Box::new(Self {}));
    }
}

impl DbKind for Mansion {
    fn validate(&self, key: &Token, block: &Block, data: &Everything) {
        let mut vd = Validator::new(block, data);
        let mut sc = ScopeContext::new(Scopes::Mansion, key);

        let loca = format!("mansion_{key}");
        data.verify_exists_implied(Item::Localization, &loca, key);
        let loca = format!("mansion_{key}_desc");
        data.verify_exists_implied(Item::Localization, &loca, key);

        vd.field_item("trade_league", Item::TradeLeague);
        vd.field_item("patrician_family", Item::PatricianFamily);
        vd.field_item("owner", Item::Character);
        vd.field_integer("level");
        vd.field_integer("max_level");

        vd.field_validated_block_sc("modifier", &mut sc, |block, data, sc| {
            let mut vd = Validator::new(block, data);
            validate_modifs(block, data, ModifKinds::Mansion.union(ModifKinds::Character).union(ModifKinds::TradeMarket), vd);
        });
    }
}

#[derive(Clone, Debug)]
pub struct BuildingNeed {}

inventory::submit! {
    ItemLoader::Normal(Item::BuildingNeed, BuildingNeed::add)
}

impl BuildingNeed {
    pub fn add(db: &mut Db, key: Token, block: Block) {
        db.add(Item::BuildingNeed, key, block, Box::new(Self {}));
    }
}

impl DbKind for BuildingNeed {
    fn validate(&self, key: &Token, block: &Block, data: &Everything) {
        let mut vd = Validator::new(block, data);
        let mut sc = ScopeContext::new(Scopes::BuildingNeed, key);

        let loca = format!("building_need_{key}");
        data.verify_exists_implied(Item::Localization, &loca, key);
        let loca = format!("building_need_{key}_desc");
        data.verify_exists_implied(Item::Localization, &loca, key);

        vd.field_choice("need_type", &["food", "goods", "services", "luxury", "military", "religious"]);
        vd.field_item("required_building", Item::Building);
        vd.field_integer("level");
        vd.field_script_value("satisfaction", &mut sc);

        vd.field_validated_block_sc("modifier", &mut sc, |block, data, sc| {
            let mut vd = Validator::new(block, data);
            validate_modifs(block, data, ModifKinds::HoldingType.union(ModifKinds::County).union(ModifKinds::Province), vd);
        });
    }
}

#[derive(Clone, Debug)]
pub struct RoadType {}

inventory::submit! {
    ItemLoader::Normal(Item::RoadType, RoadType::add)
}

impl RoadType {
    pub fn add(db: &mut Db, key: Token, block: Block) {
        db.add(Item::RoadType, key, block, Box::new(Self {}));
    }
}

impl DbKind for RoadType {
    fn validate(&self, key: &Token, block: &Block, data: &Everything) {
        let mut vd = Validator::new(block, data);

        let loca = format!("road_type_{key}");
        data.verify_exists_implied(Item::Localization, &loca, key);
        let loca = format!("road_type_{key}_desc");
        data.verify_exists_implied(Item::Localization, &loca, key);

        vd.field_integer("tier");
        vd.field_integer("max_tier");
        vd.field_item("icon", Item::File);
        vd.field_item("map_icon", Item::File);
        vd.field_item("construction_building", Item::Building);
        vd.field_list("provinces");
        vd.field_integer("spline_asset_id");

        vd.field_validated_block("modifier", |block, data| {
            let mut vd = Validator::new(block, data);
            validate_modifs(block, data, ModifKinds::Road, vd);
        });
    }
}

#[derive(Clone, Debug)]
pub struct Road {}

inventory::submit! {
    ItemLoader::Normal(Item::Road, Road::add)
}

impl Road {
    pub fn add(db: &mut Db, key: Token, block: Block) {
        db.add(Item::Road, key, block, Box::new(Self {}));
    }
}

impl DbKind for Road {
    fn validate(&self, key: &Token, block: &Block, data: &Everything) {
        let mut vd = Validator::new(block, data);
        let mut sc = ScopeContext::new(Scopes::Road, key);

        let loca = format!("road_{key}");
        data.verify_exists_implied(Item::Localization, &loca, key);

        vd.field_item("road_type", Item::RoadType);
        vd.field_integer("tier");
        vd.field_item("from_province", Item::Province);
        vd.field_item("to_province", Item::Province);
        vd.field_item("owner", Item::Character);
        vd.field_list("provinces");
        vd.field_integer("spline_asset_id");

        vd.multi_field_validated_block("province_on_route", |block, data| {
            let mut vd = Validator::new(block, data);
            vd.field_item("province", Item::Province);
        });

        vd.field_validated_block_sc("modifier", &mut sc, |block, data, sc| {
            let mut vd = Validator::new(block, data);
            validate_modifs(block, data, ModifKinds::Road, vd);
        });
    }
}