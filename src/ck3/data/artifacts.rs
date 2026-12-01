use crate::block::Block;
use crate::context::ScopeContext;
use crate::db::{Db, DbKind};
use crate::everything::Everything;
use crate::item::{Item, ItemLoader};
use crate::scopes::Scopes;
use crate::token::Token;
use crate::tooltipped::Tooltipped;
use crate::trigger::validate_trigger;
use crate::validator::Validator;

#[derive(Clone, Debug)]
pub struct ArtifactType {}

inventory::submit! {
    ItemLoader::Normal(Item::ArtifactType, ArtifactType::add)
}

impl ArtifactType {
    pub fn add(db: &mut Db, key: Token, block: Block) {
        db.add(Item::ArtifactType, key, block, Box::new(Self {}));
    }
}

impl DbKind for ArtifactType {
    fn validate(&self, key: &Token, block: &Block, data: &Everything) {
        let mut vd = Validator::new(block, data);

        data.verify_exists(Item::Localization, key);
        let loca = format!("{key}_desc");
        data.verify_exists_implied(Item::Localization, &loca, key);

        vd.field_item("rarity", Item::ArtifactRarity);
        vd.field_item("slot", Item::ArtifactSlot);
        vd.field_bool("can_be_gifted");
        vd.field_bool("can_be_stolen");
        vd.field_bool("is_unique");
        vd.field_list_items("required_features", Item::ArtifactFeature);
        vd.field_list_items("optional_features", Item::ArtifactFeature);
        vd.field_validated_block("required_features", |block, data| {
            let mut vd = Validator::new(block, data);
            vd.multi_field_item("", Item::ArtifactFeature);
        });
        vd.field_validated_block("optional_features", |block, data| {
            let mut vd = Validator::new(block, data);
            vd.multi_field_item("", Item::ArtifactFeature);
        });
        vd.field_bool("can_reforge");
        vd.field_bool("can_repair");
        vd.field_item("default_visuals", Item::ArtifactVisual);

        vd.field_validated_block("on_held", |block, data| {
            let mut vd = Validator::new(block, data);
        });
        vd.field_validated_block("on_lost", |block, data| {
            let mut vd = Validator::new(block, data);
        });
    }
}

#[derive(Clone, Debug)]
pub struct ArtifactFeature {}

inventory::submit! {
    ItemLoader::Normal(Item::ArtifactFeature, ArtifactFeature::add)
}

impl ArtifactFeature {
    pub fn add(db: &mut Db, key: Token, block: Block) {
        db.add(Item::ArtifactFeature, key, block, Box::new(Self {}));
    }
}

impl DbKind for ArtifactFeature {
    fn validate(&self, key: &Token, block: &Block, data: &Everything) {
        let mut vd = Validator::new(block, data);

        data.verify_exists(Item::Localization, key);
        let loca = format!("{key}_desc");
        data.verify_exists_implied(Item::Localization, &loca, key);

        vd.field_item("group", Item::ArtifactFeatureGroup);
        vd.field_bool("is_bad");
        vd.field_trigger("trigger", crate::tooltipped::Tooltipped::No, &mut ScopeContext::new(crate::scopes::Scopes::Artifact, key));
        vd.field_script_value("weight", &mut ScopeContext::new(crate::scopes::Scopes::Artifact, key));

        vd.field_validated_block("modifier", |block, data| {
            let mut vd = Validator::new(block, data);
        });
    }
}

#[derive(Clone, Debug)]
pub struct ArtifactFeatureGroup {}

inventory::submit! {
    ItemLoader::Normal(Item::ArtifactFeatureGroup, ArtifactFeatureGroup::add)
}

impl ArtifactFeatureGroup {
    pub fn add(db: &mut Db, key: Token, block: Block) {
        db.add(Item::ArtifactFeatureGroup, key, block, Box::new(Self {}));
    }
}

impl DbKind for ArtifactFeatureGroup {
    fn validate(&self, key: &Token, block: &Block, data: &Everything) {
        let mut vd = Validator::new(block, data);

        data.verify_exists(Item::Localization, key);
        let loca = format!("{key}_desc");
        data.verify_exists_implied(Item::Localization, &loca, key);

        vd.field_bool("is_bad");
    }
}

#[derive(Clone, Debug)]
pub struct ArtifactSlot {}

inventory::submit! {
    ItemLoader::Normal(Item::ArtifactSlot, ArtifactSlot::add)
}

impl ArtifactSlot {
    pub fn add(db: &mut Db, key: Token, block: Block) {
        db.add(Item::ArtifactSlot, key, block, Box::new(Self {}));
    }
}

impl DbKind for ArtifactSlot {
    fn validate(&self, key: &Token, block: &Block, data: &Everything) {
        let mut vd = Validator::new(block, data);

        data.verify_exists(Item::Localization, key);
        let loca = format!("{key}_desc");
        data.verify_exists_implied(Item::Localization, &loca, key);

        vd.field_bool("is_primary");
        vd.field_choice("type", &["helmet", "armor", "regalia", "primary_armament", "one_handed", "two_handed", "off_hand", "ranged", "mount", "pet", "headgear", "clothing", "accessory", "jewelry", "artifact", "book", "container", "other", "miscellaneous", "brooch", "journal", "wall_big", "wall_small", "throne", "sculpture", "pedestal", "library", "curio", "creature"]);
        vd.field_choice("category", &["inventory", "court", "equipment", "display", "other"]);
        vd.field_any_cmp("icon");
        vd.field_bool("holy_site");
        vd.field_bool("allow_any_type_or_category");
        
        let mut sc = ScopeContext::new(crate::scopes::Scopes::Artifact, key);
        vd.field_validated_block("available", |block, data| {
            validate_trigger(block, data, &mut sc, crate::tooltipped::Tooltipped::No);
        });
    }
}

#[derive(Clone, Debug)]
pub struct ArtifactTemplate {}

inventory::submit! {
    ItemLoader::Normal(Item::ArtifactTemplate, ArtifactTemplate::add)
}

impl ArtifactTemplate {
    pub fn add(db: &mut Db, key: Token, block: Block) {
        db.add(Item::ArtifactTemplate, key, block, Box::new(Self {}));
    }
}

impl DbKind for ArtifactTemplate {
    fn validate(&self, key: &Token, block: &Block, data: &Everything) {
        let mut vd = Validator::new(block, data);

        data.verify_exists(Item::Localization, key);
        let loca = format!("{key}_desc");
        data.verify_exists_implied(Item::Localization, &loca, key);

        vd.field_item("type", Item::ArtifactType);
        vd.multi_field_item("features", Item::ArtifactFeature);
        
        let mut sc = ScopeContext::new(crate::scopes::Scopes::Artifact, key);
        vd.field_validated_block("can_equip", |block, data| {
            validate_trigger(block, data, &mut sc, crate::tooltipped::Tooltipped::No);
        });
        vd.field_validated_block("can_benefit", |block, data| {
            validate_trigger(block, data, &mut sc, crate::tooltipped::Tooltipped::No);
        });
        vd.field_validated_block("fallback", |block, data| {
            let mut vd = Validator::new(block, data);
            let mut sc = ScopeContext::new(crate::scopes::Scopes::Character, key);
            crate::modif::validate_modifs(block, data, crate::ck3::modif::ModifKinds::Character, vd);
        });
        vd.field_validated_block("is_holy_relic", |block, data| {
            validate_trigger(block, data, &mut sc, crate::tooltipped::Tooltipped::No);
        });
        vd.field_validated_block("can_repair", |block, data| {
            validate_trigger(block, data, &mut sc, crate::tooltipped::Tooltipped::No);
        });
        vd.field_validated_block("can_reforge", |block, data| {
            validate_trigger(block, data, &mut sc, crate::tooltipped::Tooltipped::No);
        });
        vd.field_bool("unique");
        vd.field_validated_block("ai_score", |block, data| {
            let mut vd = Validator::new(block, data);
            vd.field_numeric("value");
        });
    }
}

#[derive(Clone, Debug)]
pub struct ArtifactVisual {}

inventory::submit! {
    ItemLoader::Normal(Item::ArtifactVisual, ArtifactVisual::add)
}

impl ArtifactVisual {
    pub fn add(db: &mut Db, key: Token, block: Block) {
        db.add(Item::ArtifactVisual, key, block, Box::new(Self {}));
    }
}

impl DbKind for ArtifactVisual {
    fn validate(&self, key: &Token, block: &Block, data: &Everything) {
        let mut vd = Validator::new(block, data);

        data.verify_exists(Item::Localization, key);
        let loca = format!("{key}_desc");
        data.verify_exists_implied(Item::Localization, &loca, key);

        vd.field_item("texture", Item::TextureFile);
        vd.field_item("model", Item::File);
        vd.field_any_cmp("icon");
        vd.field_any_cmp("asset");
        vd.field_item("default_type", Item::ArtifactSlot);
        vd.field_value("pedestal");
        vd.field_value("support_type");
    }
}

#[derive(Clone, Debug)]
pub struct ArtifactBlueprint {}

inventory::submit! {
    ItemLoader::Normal(Item::ArtifactBlueprint, ArtifactBlueprint::add)
}

impl ArtifactBlueprint {
    pub fn add(db: &mut Db, key: Token, block: Block) {
        db.add(Item::ArtifactBlueprint, key, block, Box::new(Self {}));
    }
}

impl DbKind for ArtifactBlueprint {
    fn validate(&self, key: &Token, block: &Block, data: &Everything) {
        let mut vd = Validator::new(block, data);

        data.verify_exists(Item::Localization, key);
        let loca = format!("{key}_desc");
        data.verify_exists_implied(Item::Localization, &loca, key);

        vd.field_item("template", Item::ArtifactTemplate);
        vd.field_item("in_type", Item::ArtifactType);
        vd.field_item("in_visuals", Item::ArtifactVisual);
        vd.field_item("out_type", Item::ArtifactType);
        vd.field_item("out_visuals", Item::ArtifactVisual);
        vd.field_list_items("disallowed_modifiers", Item::Modifier);
        vd.field_list_items("replacement_modifiers", Item::Modifier);
    }
}