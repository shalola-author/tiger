use crate::block::Block;
use crate::context::ScopeContext;
use crate::ck3::validate::validate_cost;
use crate::db::{Db, DbKind};
use crate::everything::Everything;
use crate::item::{Item, ItemLoader};
use crate::scopes::Scopes;
use crate::token::Token;
use crate::tooltipped::Tooltipped;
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
        vd.field_item("primary_building", Item::Building);
        vd.multi_field_validated_block("background", |block, data| {
            let mut vd = Validator::new(block, data);
            vd.field_trigger("trigger", Tooltipped::No, &mut ScopeContext::new(Scopes::Character, key));
            vd.field_item("reference", Item::File);
        });
        vd.field_choice("type", &["duchy_capital", "special", "great_district", "entrepot", "holding", "resource", "legendary", "regular", "trade_post", "unique"]);
        vd.field_bool("can_be_replaced");
        vd.field_trigger("is_enabled", Tooltipped::No, &mut ScopeContext::new(Scopes::Character, key));
        vd.field_trigger("can_construct_potential", Tooltipped::No, &mut ScopeContext::new(Scopes::Character, key));
        vd.field_trigger("can_construct_showing_failures_only", Tooltipped::No, &mut ScopeContext::new(Scopes::Character, key));
        vd.field_item("color", Item::File);
        vd.field_bool("show_disabled");
        vd.field_item("unlocked_by", Item::DistrictType);
        vd.field_list_items("buildings", Item::Building);
        vd.field_validated_block("triggered_name", |block, data| {
            let mut vd = Validator::new(block, data);
            vd.field_trigger("trigger", Tooltipped::No, &mut ScopeContext::new(Scopes::Character, key));
            vd.field_item("reference", Item::File);
        });
        vd.field_validated_block("rebuild_cost", |block, data| validate_cost(block, data, &mut ScopeContext::new(Scopes::Character, key)));
        vd.field_trigger("can_rebuild", Tooltipped::No, &mut ScopeContext::new(Scopes::Character, key));
    }
}