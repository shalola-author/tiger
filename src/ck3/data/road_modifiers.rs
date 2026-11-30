use crate::block::Block;
use crate::ck3::modif::ModifKinds;
use crate::db::{Db, DbKind};
use crate::everything::Everything;
use crate::item::{Item, ItemLoader};
use crate::modif::validate_modifs;
use crate::scopes::Scopes;
use crate::token::Token;
use crate::validator::Validator;

#[derive(Clone, Debug)]
pub struct RoadModifier {}

inventory::submit! {
    ItemLoader::Normal(Item::RoadModifier, RoadModifier::add)
}

impl RoadModifier {
    pub fn add(db: &mut Db, key: Token, block: Block) {
        db.add(Item::RoadModifier, key, block, Box::new(Self {}));
    }
}

impl DbKind for RoadModifier {
    fn validate(&self, key: &Token, block: &Block, data: &Everything) {
        let mut vd = Validator::new(block, data);

        data.verify_exists(Item::Localization, key);
        let loca = format!("{key}_desc");
        data.verify_exists_implied(Item::Localization, &loca, key);

        vd.field_validated_block("modifier", |block, data| {
            let vd = Validator::new(block, data);
            validate_modifs(block, data, ModifKinds::Road, vd);
        });
        vd.field_validated_block("province_modifier", |block, data| {
            let vd = Validator::new(block, data);
            validate_modifs(block, data, ModifKinds::Province, vd);
        });
        vd.field_validated_block("trade_route_modifier", |block, data| {
            let vd = Validator::new(block, data);
            validate_modifs(block, data, ModifKinds::TradeRoute, vd);
        });
        vd.field_validated_block("travel_modifier", |block, data| {
            let vd = Validator::new(block, data);
            validate_modifs(block, data, ModifKinds::Character, vd);
        });
        vd.field_validated_block("character_modifier", |block, data| {
            let vd = Validator::new(block, data);
            validate_modifs(block, data, ModifKinds::Character, vd);
        });

        vd.field_list_items("type", Item::Road);
        vd.multi_field_validated_block("tier_1", |block, data| {
            let mut vd = Validator::new(block, data);
            vd.field_validated_block("modifier", |block, data| {
                let vd = Validator::new(block, data);
                validate_modifs(block, data, ModifKinds::Road, vd);
            });
            vd.field_validated_block("province_modifier", |block, data| {
                let vd = Validator::new(block, data);
                validate_modifs(block, data, ModifKinds::Province, vd);
            });
            vd.field_validated_block("trade_route_modifier", |block, data| {
                let vd = Validator::new(block, data);
                validate_modifs(block, data, ModifKinds::TradeRoute, vd);
            });
            vd.field_validated_block("travel_modifier", |block, data| {
                let vd = Validator::new(block, data);
                validate_modifs(block, data, ModifKinds::Character, vd);
            });
            vd.field_validated_block("character_modifier", |block, data| {
                let vd = Validator::new(block, data);
                validate_modifs(block, data, ModifKinds::Character, vd);
            });
        });
        vd.multi_field_validated_block("tier_2", |block, data| {
            let mut vd = Validator::new(block, data);
            vd.field_validated_block("modifier", |block, data| {
                let vd = Validator::new(block, data);
                validate_modifs(block, data, ModifKinds::Road, vd);
            });
            vd.field_validated_block("province_modifier", |block, data| {
                let vd = Validator::new(block, data);
                validate_modifs(block, data, ModifKinds::Province, vd);
            });
            vd.field_validated_block("trade_route_modifier", |block, data| {
                let vd = Validator::new(block, data);
                validate_modifs(block, data, ModifKinds::TradeRoute, vd);
            });
            vd.field_validated_block("travel_modifier", |block, data| {
                let vd = Validator::new(block, data);
                validate_modifs(block, data, ModifKinds::Character, vd);
            });
            vd.field_validated_block("character_modifier", |block, data| {
                let vd = Validator::new(block, data);
                validate_modifs(block, data, ModifKinds::Character, vd);
            });
        });
        vd.multi_field_validated_block("tier_3", |block, data| {
            let mut vd = Validator::new(block, data);
            vd.field_validated_block("modifier", |block, data| {
                let vd = Validator::new(block, data);
                validate_modifs(block, data, ModifKinds::Road, vd);
            });
            vd.field_validated_block("province_modifier", |block, data| {
                let vd = Validator::new(block, data);
                validate_modifs(block, data, ModifKinds::Province, vd);
            });
            vd.field_validated_block("trade_route_modifier", |block, data| {
                let vd = Validator::new(block, data);
                validate_modifs(block, data, ModifKinds::TradeRoute, vd);
            });
            vd.field_validated_block("travel_modifier", |block, data| {
                let vd = Validator::new(block, data);
                validate_modifs(block, data, ModifKinds::Character, vd);
            });
            vd.field_validated_block("character_modifier", |block, data| {
                let vd = Validator::new(block, data);
                validate_modifs(block, data, ModifKinds::Character, vd);
            });
        });
        vd.multi_field_validated_block("tier_4", |block, data| {
            let mut vd = Validator::new(block, data);
            vd.field_validated_block("modifier", |block, data| {
                let vd = Validator::new(block, data);
                validate_modifs(block, data, ModifKinds::Road, vd);
            });
            vd.field_validated_block("province_modifier", |block, data| {
                let vd = Validator::new(block, data);
                validate_modifs(block, data, ModifKinds::Province, vd);
            });
            vd.field_validated_block("trade_route_modifier", |block, data| {
                let vd = Validator::new(block, data);
                validate_modifs(block, data, ModifKinds::TradeRoute, vd);
            });
            vd.field_validated_block("travel_modifier", |block, data| {
                let vd = Validator::new(block, data);
                validate_modifs(block, data, ModifKinds::Character, vd);
            });
            vd.field_validated_block("character_modifier", |block, data| {
                let vd = Validator::new(block, data);
                validate_modifs(block, data, ModifKinds::Character, vd);
            });
        });
        vd.multi_field_validated_block("tier_5", |block, data| {
            let mut vd = Validator::new(block, data);
            vd.field_validated_block("modifier", |block, data| {
                let vd = Validator::new(block, data);
                validate_modifs(block, data, ModifKinds::Road, vd);
            });
            vd.field_validated_block("province_modifier", |block, data| {
                let vd = Validator::new(block, data);
                validate_modifs(block, data, ModifKinds::Province, vd);
            });
            vd.field_validated_block("trade_route_modifier", |block, data| {
                let vd = Validator::new(block, data);
                validate_modifs(block, data, ModifKinds::TradeRoute, vd);
            });
            vd.field_validated_block("travel_modifier", |block, data| {
                let vd = Validator::new(block, data);
                validate_modifs(block, data, ModifKinds::Character, vd);
            });
            vd.field_validated_block("character_modifier", |block, data| {
                let vd = Validator::new(block, data);
                validate_modifs(block, data, ModifKinds::Character, vd);
            });
        });
    }
}