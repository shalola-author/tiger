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
pub struct Republic {}

inventory::submit! {
    ItemLoader::Normal(Item::Republic, Republic::add)
}

impl Republic {
    pub fn add(db: &mut Db, key: Token, block: Block) {
        db.add(Item::Republic, key, block, Box::new(Self {}));
    }
}

impl DbKind for Republic {
    fn validate(&self, key: &Token, block: &Block, data: &Everything) {
        let mut vd = Validator::new(block, data);
        let mut sc = ScopeContext::new(Scopes::Republic, key);

        let loca = format!("republic_{key}");
        data.verify_exists_implied(Item::Localization, &loca, key);
        let loca = format!("republic_{key}_desc");
        data.verify_exists_implied(Item::Localization, &loca, key);

        vd.field_item("capital", Item::Title);
        vd.field_item("trade_league", Item::TradeLeague);
        vd.field_item("constitution", Item::RepublicLaw);

        vd.multi_field_validated_block("patrician_family", |block, data| {
            let mut vd = Validator::new(block, data);
            vd.field_item("family", Item::PatricianFamily);
            vd.field_item("head", Item::Character);
        });

        vd.multi_field_validated_block("law", |block, data| {
            let mut vd = Validator::new(block, data);
            let mut sc = ScopeContext::new(Scopes::RepublicLaw, key);
            vd.field_item("republic_law", Item::RepublicLaw);
            vd.field_integer("level");
        });

        vd.field_validated_block("election", |block, data| {
            let mut vd = Validator::new(block, data);
            vd.field_item("doge", Item::Character);
            vd.field_item("major_assembly", Item::Character);
            vd.field_item("minor_assembly", Item::Character);
            vd.field_validated_block_sc("candidate_score", &mut sc, |block, data, sc| {
                let mut vd = Validator::new(block, data);
                vd.field_item("character", Item::Character);
                vd.field_script_value("score", sc);
            });
        });

        vd.field_validated_block("government_modifier", |block, data| {
            let mut vd = Validator::new(block, data);
            validate_modifs(block, data, ModifKinds::Character, vd);
        });
    }
}

#[derive(Clone, Debug)]
pub struct RepublicLaw {}

inventory::submit! {
    ItemLoader::Normal(Item::RepublicLaw, RepublicLaw::add)
}

impl RepublicLaw {
    pub fn add(db: &mut Db, key: Token, block: Block) {
        db.add(Item::RepublicLaw, key, block, Box::new(Self {}));
    }
}

impl DbKind for RepublicLaw {
    fn validate(&self, key: &Token, block: &Block, data: &Everything) {
        let mut vd = Validator::new(block, data);
        let mut sc = ScopeContext::new(Scopes::RepublicLaw, key);

        let loca = format!("republic_law_{key}");
        data.verify_exists_implied(Item::Localization, &loca, key);
        let loca = format!("republic_law_{key}_desc");
        data.verify_exists_implied(Item::Localization, &loca, key);

        vd.field_choice("law_type", &["administration", "succession", "trade", "military", "religion"]);
        vd.field_integer("max_level");
        vd.field_integer("min_level");

        vd.field_validated_block("passing", |block, data| {
            let mut vd = Validator::new(block, data);
            vd.field_item("voting_session", Item::Scheme);
            vd.field_item("required_majority", Item::Define);
        });

        vd.multi_field_validated_block("level", |block, data| {
            let mut vd = Validator::new(block, data);
            let mut sc = ScopeContext::new(Scopes::Value, key);
            vd.field_integer("level");
            vd.field_item("description", Item::Localization);
            vd.field_validated_block_sc("modifier", &mut sc, |block, data, sc| {
                let mut vd = Validator::new(block, data);
                validate_modifs(block, data, ModifKinds::Republic.union(ModifKinds::Character).union(ModifKinds::TradeMarket).union(ModifKinds::TradeRoute), vd);
            });
        });
    }
}

#[derive(Clone, Debug)]
pub struct RepublicConstitution {}

inventory::submit! {
    ItemLoader::Normal(Item::RepublicConstitution, RepublicConstitution::add)
}

impl RepublicConstitution {
    pub fn add(db: &mut Db, key: Token, block: Block) {
        db.add(Item::RepublicConstitution, key, block, Box::new(Self {}));
    }
}

impl DbKind for RepublicConstitution {
    fn validate(&self, key: &Token, block: &Block, data: &Everything) {
        let mut vd = Validator::new(block, data);

        let loca = format!("republic_constitution_{key}");
        data.verify_exists_implied(Item::Localization, &loca, key);

        vd.field_item("republic", Item::Republic);
        vd.field_item("trade_league", Item::TradeLeague);

        vd.multi_field_validated_block("law", |block, data| {
            let mut vd = Validator::new(block, data);
            vd.field_item("republic_law", Item::RepublicLaw);
            vd.field_integer("level");
        });

        vd.field_validated_block("modifier", |block, data| {
            let mut vd = Validator::new(block, data);
            validate_modifs(block, data, ModifKinds::Republic, vd);
        });
    }
}

#[derive(Clone, Debug)]
pub struct RepublicAdministration {}

inventory::submit! {
    ItemLoader::Normal(Item::RepublicAdministration, RepublicAdministration::add)
}

impl RepublicAdministration {
    pub fn add(db: &mut Db, key: Token, block: Block) {
        db.add(Item::RepublicAdministration, key, block, Box::new(Self {}));
    }
}

impl DbKind for RepublicAdministration {
    fn validate(&self, key: &Token, block: &Block, data: &Everything) {
        let mut vd = Validator::new(block, data);

        let loca = format!("republic_administration_{key}");
        data.verify_exists_implied(Item::Localization, &loca, key);

        vd.field_item("republic", Item::Republic);
        vd.field_item("type", Item::RepublicAdministrationType);
    }
}

#[derive(Clone, Debug)]
pub struct RepublicAdministrationType {}

inventory::submit! {
    ItemLoader::Normal(Item::RepublicAdministrationType, RepublicAdministrationType::add)
}

impl RepublicAdministrationType {
    pub fn add(db: &mut Db, key: Token, block: Block) {
        db.add(Item::RepublicAdministrationType, key, block, Box::new(Self {}));
    }
}

impl DbKind for RepublicAdministrationType {
    fn validate(&self, key: &Token, block: &Block, data: &Everything) {
        let mut vd = Validator::new(block, data);
        let mut sc = ScopeContext::new(Scopes::RepublicAdministrationType, key);

        let loca = format!("republic_administration_{key}");
        data.verify_exists_implied(Item::Localization, &loca, key);

        vd.field_validated_block_sc("modifier", &mut sc, |block, data, sc| {
            let mut vd = Validator::new(block, data);
            validate_modifs(block, data, ModifKinds::Republic, vd);
        });
    }
}