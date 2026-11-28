import re

# Map trigger.log scope names to Scopes:: enum values
SCOPE_MAP = {
    'character': 'Scopes::Character',
    'province': 'Scopes::Province',
    'landed_title': 'Scopes::LandedTitle',
    'dynasty': 'Scopes::Dynasty',
    'building': 'Scopes::HoldingType',  # no Building scope, use HoldingType
    'trade_market': 'Scopes::TradeMarket',
    'district': 'Scopes::HoldingType',  # no District scope, use HoldingType
    'district_type': 'Scopes::HoldingType',
    'culture': 'Scopes::Culture',
    'doctrine': 'Scopes::Doctrine',
    'rite': 'Scopes::Rite',
    'great_project': 'Scopes::GreatProject',
    'activity': 'Scopes::Activity',
    'none': 'Scopes::None',
    'trade_route': 'Scopes::TradeRoute',
    'trade_good_category': 'Scopes::TradeGoodCategory',
    'trade_good_type': 'Scopes::TradeGoodType',
    'holding': 'Scopes::HoldingType',
    'holding_type': 'Scopes::HoldingType',
    'government': 'Scopes::GovernmentType',
    'government_type': 'Scopes::GovernmentType',
    'character_interaction_category': 'Scopes::CharacterInteractionCategory',
    'scheme': 'Scopes::Scheme',
    'artifact': 'Scopes::Artifact',
    'artifact_type': 'Scopes::ArtifactType',
    'artifact_trait': 'Scopes::ArtifactTrait',
    'artifact_slot': 'Scopes::ArtifactSlot',
    'court_position': 'Scopes::CourtPosition',
    'court_position_type': 'Scopes::CourtPositionType',
    'tradition': 'Scopes::Tradition',
    'tenet': 'Scopes::Tenet',
    'lifestyle': 'Scopes::Lifestyle',
    'men_at_arms_type': 'Scopes::MenAtArmsType',
    'modifier': 'Scopes::Modifier',
    'title': 'Scopes::LandedTitle',
    'title_type': 'Scopes::TitleType',
    'terrain': 'Scopes::Terrain',
    'terrain_type': 'Scopes::TerrainType',
    'road': 'Scopes::Road',
    'road_modifier': 'Scopes::RoadModifier',
    'trade_good': 'Scopes::TradeGoodType',
    'market': 'Scopes::TradeMarket',
    'scheme_type': 'Scopes::SchemeType',
    'spiritual_fulfillment': 'Scopes::SpiritualFulfillment',
    'story_cycle': 'Scopes::StoryCycle',
    'task_contract': 'Scopes::TaskContract',
    'trait': 'Scopes::Trait',
    'hook': 'Scopes::Hook',
    'focus': 'Scopes::Focus',
    'situation': 'Scopes::Situation',
    'struggle': 'Scopes::Struggle',
    'county': 'Scopes::County',
    'barony': 'Scopes::Barony',
    'geographical_region': 'Scopes::GeographicalRegion',
    'situation_sub_region': 'Scopes::SituationSubRegion',
    'situation_participant_group': 'Scopes::SituationParticipantGroup',
    'travel_plan': 'Scopes::TravelPlan',
    'toll_level': 'Scopes::TollLevel',
    'government_flag': 'Scopes::GovernmentFlag',
    'commander_type': 'Scopes::CommanderType',
    'councillor_type': 'Scopes::CouncillorType',
    'situation_type': 'Scopes::SituationType',
    'house': 'Scopes::House',
    'confederation': 'Scopes::Confederation',
    'legend': 'Scopes::Legend',
    'leadership_role': 'Scopes::LeadershipRole',
    'innovation': 'Scopes::Innovation',
    'legacy_tag': 'Scopes::LegacyTag',
    'god_parent': 'Scopes::GodParent',
    'relation': 'Scopes::Relation',
    'custom_loc': 'Scopes::CustomLoc',
}

# Argument type map - default to Boolean, but use specific types for known triggers
ARG_TYPE_MAP = {
    # Value-returning triggers (used in expressions)
    'total_monthly_tax_income': 'CompareValueWarnEq',
    'province_size_level': 'CompareValue',
    'total_monthly_agricultural_income': 'CompareValue',
    'total_monthly_urban_income': 'CompareValue',
    'total_monthly_civic_income': 'CompareValue',
    'total_monthly_religious_income': 'CompareValue',
    'monthly_artisan_tax': 'CompareValue',
    'monthly_agricultural_tax': 'CompareValue',
    'monthly_urban_tax': 'CompareValue',
    'monthly_civic_tax': 'CompareValue',
    'monthly_religious_tax': 'CompareValue',
    'monthly_woodland_tax': 'CompareValue',
    'commerce_tax_mult': 'CompareValue',
    'mining_tax_mult': 'CompareValue',
    'control_baseline_add': 'CompareValue',
    'control_baseline_mult': 'CompareValue',
    'popular_opinion_add': 'CompareValue',
    'food_supply_add': 'CompareValue',
    'province_size_baseline_add': 'CompareValue',
    'prosperity_per_province_size_level': 'CompareValue',
    'monthly_popular_opinion_change': 'CompareValue',
    'monthly_control_change_per_province_size_level': 'CompareValue',
    'monthly_control_change_when_above_baseline_add': 'CompareValue',
    'monthly_control_change_when_above_baseline_mult': 'CompareValue',
    'monthly_control_change_when_below_baseline_add': 'CompareValue',
    'monthly_control_change_when_below_baseline_mult': 'CompareValue',
    'monthly_province_size_change_add': 'CompareValue',
    'monthly_province_size_change_mult': 'CompareValue',
    'monthly_province_size_change_when_above_baseline_add': 'CompareValue',
    'monthly_province_size_change_when_above_baseline_mult': 'CompareValue',
    'monthly_province_size_change_when_below_baseline_add': 'CompareValue',
    'monthly_province_size_change_when_below_baseline_mult': 'CompareValue',
    'stationed_maa_damage_add': 'CompareValue',
    'stationed_maa_damage_mult': 'CompareValue',
    'stationed_maa_pursuit_add': 'CompareValue',
    'stationed_maa_pursuit_mult': 'CompareValue',
    'stationed_maa_screen_add': 'CompareValue',
    'stationed_maa_screen_mult': 'CompareValue',
    'stationed_maa_siege_value_add': 'CompareValue',
    'stationed_maa_siege_value_mult': 'CompareValue',
    'stationed_maa_toughness_add': 'CompareValue',
    'stationed_maa_toughness_mult': 'CompareValue',
    'stationed_maa_control_value_add': 'CompareValue',
    'stationed_maa_control_value_mult': 'CompareValue',
    'stationed_maa_reinforcement_rate': 'CompareValue',
    'mercenary_hire_limit': 'CompareValue',
    'popular_opinion_mult': 'CompareValue',
    'different_faith_popular_opinion_mult': 'CompareValue',
    'different_faith_popular_opinion_mult_even_if_baron': 'CompareValue',
    'trade_good_ceramics_production_add': 'CompareValue',
    'trade_good_beer_production_mult': 'CompareValue',
    'trade_category_books_production_mult': 'CompareValue',
    'trade_category_cereals_production_mult': 'CompareValue',
    'trade_category_all_production_mult': 'CompareValue',
    'trade_category_books_xp_gain_mult': 'CompareValue',
    'trade_category_books_xp_loss_mult': 'CompareValue',
    'trade_category_beasts_of_burden_xp_gain_mult': 'CompareValue',
    'trade_category_beasts_of_burden_xp_loss_mult': 'CompareValue',
    'trade_category_beasts_of_burden_xp_decline_mult': 'CompareValue',
    'has_opinion_modifier': 'CompareValue',
    'has_trait_rank': 'CompareValue',
    'num_of_relation_activity_recurrer': 'CompareValue',
    'num_of_relation_antiquarian': 'CompareValue',
    'num_of_relation_best_friend': 'CompareValue',
    'num_of_relation_blood_brother': 'CompareValue',
    'num_of_relation_bully': 'CompareValue',
    'num_of_relation_court_physician': 'CompareValue',
    'num_of_relation_creditor': 'CompareValue',
    'num_of_relation_debtor': 'CompareValue',
    'num_of_relation_disciple': 'CompareValue',
    'num_of_relation_elder': 'CompareValue',
    'num_of_relation_external_clerical_puppet': 'CompareValue',
    'num_of_relation_external_clerical_puppeteer': 'CompareValue',
    'num_of_relation_external_ruler_puppet': 'CompareValue',
    'num_of_relation_external_ruler_puppeteer': 'CompareValue',
    'num_of_relation_favorite_child': 'CompareValue',
    'num_of_relation_fellow_disciple': 'CompareValue',
    'num_of_relation_friend': 'CompareValue',
    'num_of_relation_grudge': 'CompareValue',
    'num_of_relation_guardian': 'CompareValue',
    'num_of_relation_intrigue_mentor': 'CompareValue',
    'num_of_relation_intrigue_student': 'CompareValue',
    'num_of_relation_lover': 'CompareValue',
    'num_of_relation_mentor': 'CompareValue',
    'num_of_relation_nemesis': 'CompareValue',
    'num_of_relation_nursed_child': 'CompareValue',
    'num_of_relation_oaf': 'CompareValue',
    'num_of_relation_old_flame': 'CompareValue',
    'num_of_relation_potential_friend': 'CompareValue',
    'num_of_relation_potential_hook': 'CompareValue',
    'num_of_relation_potential_lover': 'CompareValue',
    'num_of_relation_potential_rival': 'CompareValue',
    'num_of_relation_puppet_diarch': 'CompareValue',
    'num_of_relation_puppet_liege': 'CompareValue',
    'num_of_relation_rival': 'CompareValue',
    'num_of_relation_soldier_friend': 'CompareValue',
    'num_of_relation_soulmate': 'CompareValue',
    'num_of_relation_student': 'CompareValue',
    'num_of_relation_victim': 'CompareValue',
    'num_of_relation_ward': 'CompareValue',
    'num_of_relation_wedding_bad_fertility': 'CompareValue',
    'num_of_relation_wedding_good_fertility': 'CompareValue',
    'num_of_relation_wedding_very_bad_fertility': 'CompareValue',
    'num_of_relation_wedding_very_good_fertility': 'CompareValue',
    'num_of_relation_wet_nurse': 'CompareValue',
    'province_size': 'Scope',
    'province_size_baseline': 'Scope',
    'reverse_has_opinion_modifier': 'CompareValue',
    'realm_to_title_distance_squared': 'CompareValue',
    'squared_distance': 'CompareValue',
    'is_value_in_global_variable_map': 'CompareValue',
    'is_value_in_local_variable_map': 'CompareValue',
    'is_value_in_variable_map': 'CompareValue',
    'great_project_type': 'Item',
    'has_trade_good_type': 'Item',
    'has_category': 'Item',
    'has_building_flag': 'Item',
    'has_building_with_flag': 'Block',
    'building_levies': 'CompareValue',
    'building_max_garrison': 'CompareValue',
    'county_has_district': 'Boolean',
    'county_has_province_with_terrain': 'Item',
    'has_building_flag': 'Item',
    'has_building_with_flag': 'Block',
    'trade_good_need': 'Item',
    'has_category': 'Item',
    'building_levies': 'CompareValue',
    'building_max_garrison': 'CompareValue',
    'county_has_district': 'Boolean',
    'county_has_province_with_terrain': 'Item',
    'has_building_flag': 'Item',
    'has_building_with_flag': 'Block',
}

# Read triggers from triggers.log
with open(r'C:\Users\Homr\Documents\Paradox Interactive\Crusader Kings III\logs\triggers.log', 'r', encoding='utf-8', errors='ignore') as f:
    content = f.read()

# Parse trigger entries: each entry starts with "name - description" then has "Supported Scopes: ..."
entries = re.findall(r'^([a-z_][a-z0-9_]*) - (.*?)\n(?:.*?\n)*?Supported Scopes: ([^\n]+)', content, re.MULTILINE | re.DOTALL)

trigger_info = {}
for name, desc, scopes_str in entries:
    scopes = [s.strip() for s in scopes_str.split(',')]
    desc_lower = desc.lower()
    
    # Determine argument type from description
    arg_type = 'Boolean'  # default
    if name in ARG_TYPE_MAP:
        arg_type = ARG_TYPE_MAP[name]
    elif 'block' in desc_lower or 'trigger' in desc_lower:
        arg_type = 'Block'
    elif 'item' in desc_lower or 'key' in desc_lower or 'definition' in desc_lower:
        arg_type = 'Item'
    elif 'scope' in desc_lower and 'supported scopes' not in desc_lower:
        arg_type = 'Scope'
    elif 'value' in desc_lower or 'compare' in desc_lower or 'mult' in desc_lower or 'add' in desc_lower:
        arg_type = 'CompareValue'
    
    trigger_info[name] = (scopes, arg_type, desc[:100])

# Read existing triggers
with open(r'src\ck3\tables\triggers.rs', 'r', encoding='utf-8', errors='ignore') as f:
    fcontent = f.read()

validator_triggers = set(re.findall(r'\(Scopes::[A-Za-z_:]+,\s*"([a-z_][a-z0-9_]*)"', fcontent))

missing = set(trigger_info.keys()) - validator_triggers

# Separate iterators (any_, every_, random_) from regular triggers
iterators = sorted([t for t in missing if t.startswith(('any_', 'every_', 'random_'))])
regular_triggers = sorted([t for t in missing if not t.startswith(('any_', 'every_', 'random_'))])

print(f'Total missing triggers: {len(missing)}')
print(f'  - Iterators: {len(iterators)}')
print(f'  - Regular triggers: {len(regular_triggers)}')
print()

# Generate Rust code for regular triggers
print('// === REGULAR TRIGGERS TO ADD ===')
for t in regular_triggers:
    scopes, arg_type, desc = trigger_info[t]
    scope_codes = []
    for s in scopes:
        if s in SCOPE_MAP:
            scope_codes.append(SCOPE_MAP[s])
        else:
            scope_codes.append(f'Scopes::{s.capitalize()}')
    scopes_str = ', '.join(scope_codes)
    print(f'    ({scopes_str}, "{t}", {arg_type}),')

print()
print('// === ITERATORS TO ADD ===')
for t in iterators:
    print(f'    // {t} - need to determine from/to scopes')

# Save to file
lines = []
for t in regular_triggers:
    scopes, arg_type, desc = trigger_info[t]
    scope_codes = []
    for s in scopes:
        if s in SCOPE_MAP:
            scope_codes.append(SCOPE_MAP[s])
        else:
            scope_codes.append(f'Scopes::{s.capitalize()}')
    scopes_str = ', '.join(scope_codes)
    lines.append(f'    ({scopes_str}, "{t}", {arg_type}),')

with open(r'G:\Modding\xTiger Update\xTiger\new_triggers_all.rs', 'w', encoding='utf-8') as f:
    f.write('\n'.join(lines) + '\n')
print(f'\nSaved {len(lines)} regular triggers to new_triggers_all.rs')