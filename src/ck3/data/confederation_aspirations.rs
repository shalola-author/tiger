use crate::block::Block;
use crate::ck3::modif::ModifKinds;
use crate::validate::validate_duration;
use crate::context::ScopeContext;
use crate::db::{Db, DbKind};
use crate::everything::Everything;
use crate::item::{Item, ItemLoader};
use crate::modif::validate_modifs;
use crate::report::{ErrorKey, err};
use crate::scopes::Scopes;
use crate::token::Token;
use crate::tooltipped::Tooltipped;
use crate::validator::Validator;

#[derive(Clone, Debug)]
pub struct ConfederationAspiration {}

inventory::submit! {
    ItemLoader::Normal(Item::ConfederationAspiration, ConfederationAspiration::add)
}

impl ConfederationAspiration {
    pub fn add(db: &mut Db, key: Token, block: Block) {
        db.add(Item::ConfederationAspiration, key, block, Box::new(Self {}));
    }
}

impl DbKind for ConfederationAspiration {
    fn validate(&self, key: &Token, block: &Block, data: &Everything) {
        let mut vd = Validator::new(block, data);

        data.verify_exists(Item::Localization, key);
        let loca = format!("{key}_desc");
        data.verify_exists_implied(Item::Localization, &loca, key);

        vd.field_bool("is_default");
        vd.field_bool("show_in_main_hud");
        vd.field_item("confederation_type", Item::ConfederationType);
        vd.field_validated_block("is_shown", |block, data| {
            let mut vd = Validator::new(block, data);
            vd.field_bool("always");
        });

        vd.multi_field_validated_block("level", |block, data| {
            let mut vd = Validator::new(block, data);
            vd.field_list_items("parameters", Item::BooleanHouseAspirationParameter);
            vd.field_validated_block("confederation_member_modifier", |block, data| {
                let vd = Validator::new(block, data);
                validate_modifs(block, data, ModifKinds::Character, vd);
            });
            vd.field_validated_block("confederation_leader_modifier", |block, data| {
                let vd = Validator::new(block, data);
                validate_modifs(block, data, ModifKinds::Character, vd);
            });
            vd.field_validated_block("ai_score", |block, data| {
                let mut vd = Validator::new(block, data);
                vd.field_script_value("value", &mut ScopeContext::new(Scopes::Character, key));
                vd.field_script_value("add", &mut ScopeContext::new(Scopes::Character, key));
            });
            vd.field("is_shown");
        });

        vd.field_validated_block("cooldown", |block, data| validate_duration(block, data, &mut ScopeContext::new(Scopes::Character, key)));

        vd.field_validated_block("trigger_event", |block, data| {
            let mut vd = Validator::new(block, data);
            vd.field_item("id", Item::Event);
            vd.field_bool("delayed");
        });

        vd.field_validated_block("on_changed", |block, data| {
            let mut vd = Validator::new(block, data);
            vd.field_validated_block("trigger_event", |block, data| {
                let mut vd = Validator::new(block, data);
                vd.field_item("id", Item::Event);
                vd.field_bool("delayed");
            });
        });

        vd.field_item("illustration", Item::File);
    }
}