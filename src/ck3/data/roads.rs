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
pub struct RoadNetwork {}

inventory::submit! {
    ItemLoader::Normal(Item::RoadNetwork, RoadNetwork::add)
}

impl RoadNetwork {
    pub fn add(db: &mut Db, key: Token, block: Block) {
        db.add(Item::RoadNetwork, key, block, Box::new(Self {}));
    }
}

impl DbKind for RoadNetwork {
    fn validate(&self, key: &Token, block: &Block, data: &Everything) {
        let mut vd = Validator::new(block, data);

        let loca = format!("road_network_{key}");
        data.verify_exists_implied(Item::Localization, &loca, key);

        vd.multi_field_validated_block("road", |block, data| {
            let mut vd = Validator::new(block, data);
            vd.field_item("road_type", Item::RoadType);
            vd.field_item("from", Item::Province);
            vd.field_item("to", Item::Province);
            vd.field_integer("tier");
        });

        vd.field_validated_block("modifier", |block, data| {
            let mut vd = Validator::new(block, data);
            validate_modifs(block, data, ModifKinds::Road, vd);
        });
    }
}

#[derive(Clone, Debug)]
pub struct RoadConstruction {}

inventory::submit! {
    ItemLoader::Normal(Item::RoadConstruction, RoadConstruction::add)
}

impl RoadConstruction {
    pub fn add(db: &mut Db, key: Token, block: Block) {
        db.add(Item::RoadConstruction, key, block, Box::new(Self {}));
    }
}

impl DbKind for RoadConstruction {
    fn validate(&self, key: &Token, block: &Block, data: &Everything) {
        let mut vd = Validator::new(block, data);
        let mut sc = ScopeContext::new(Scopes::Road, key);

        let loca = format!("road_construction_{key}");
        data.verify_exists_implied(Item::Localization, &loca, key);

        vd.field_item("road_type", Item::RoadType);
        vd.field_item("from_province", Item::Province);
        vd.field_item("to_province", Item::Province);
        vd.field_integer("tier");
        vd.field_script_value("construction_speed", &mut sc);
        vd.field_script_value("construction_cost", &mut sc);

        vd.field_validated_block_sc("modifier", &mut sc, |block, data, sc| {
            let mut vd = Validator::new(block, data);
            validate_modifs(block, data, ModifKinds::Road, vd);
        });
    }
}