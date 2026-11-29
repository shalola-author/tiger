use crate::block::Block;
use crate::context::ScopeContext;
use crate::db::{Db, DbKind};
use crate::everything::Everything;
use crate::item::{Item, ItemLoader};
use crate::scopes::Scopes;
use crate::token::Token;
use crate::trigger::validate_trigger;
use crate::validator::Validator;

#[derive(Clone, Debug)]
pub struct Achievement {}

inventory::submit! {
    ItemLoader::Normal(Item::Achievement, Achievement::add)
}

impl Achievement {
    pub fn add(db: &mut Db, key: Token, block: Block) {
        db.add(Item::Achievement, key, block, Box::new(Self {}));
    }
}

impl DbKind for Achievement {
    fn validate(&self, key: &Token, block: &Block, data: &Everything) {
        let mut vd = Validator::new(block, data);

        data.verify_exists(Item::Localization, key);
        let loca = format!("{key}_desc");
        data.verify_exists_implied(Item::Localization, &loca, key);

        let mut sc = ScopeContext::new(Scopes::Character, key);

        vd.field_validated_block("possible", |block, data| {
            validate_trigger(block, data, &mut sc, crate::tooltipped::Tooltipped::No);
        });

        vd.field_validated_block("happened", |block, data| {
            let mut vd = Validator::new(block, data);
            vd.field_validated_block("custom_description", |block, data| {
                let mut sc2 = ScopeContext::new(Scopes::Character, key);
                validate_trigger(block, data, &mut sc2, crate::tooltipped::Tooltipped::No);
            });
        });
    }
}