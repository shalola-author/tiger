import re

# Map trigger.log scope names to Scopes:: enum values
SCOPE_MAP = {
    'character': 'Scopes::Character',
    'province': 'Scopes::Province',
    'landed_title': 'Scopes::LandedTitle',
    'dynasty': 'Scopes::Dynasty',
    'building': 'Scopes::Building',
    'trade_market': 'Scopes::TradeMarket',
    'district': 'Scopes::District',
    'district_type': 'Scopes::DistrictType',
    'culture': 'Scopes::Culture',
    'doctrine': 'Scopes::Doctrine',
    'rite': 'Scopes::Rite',
    'great_project': 'Scopes::GreatProject',
    'activity': 'Scopes::Activity',
    'none': 'Scopes::None',
    'trade_route': 'Scopes::TradeRoute',
    'trade_good_category': 'Scopes::TradeGoodCategory',
    'trade_good_type': 'Scopes::TradeGoodType',
    'holding': 'Scopes::Holding',
    'holding_type': 'Scopes::HoldingType',
    'government': 'Scopes::Government',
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
    'trade_good': 'Scopes::TradeGood',
    'market': 'Scopes::Market',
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
}

# Map argument types from game logic
# Most triggers are Boolean, some are CompareValue, Block, Item, etc.
# We'll default to Boolean for most, but check specific known ones
ARG_TYPE_MAP = {
    # Triggers that take a value comparison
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
}

# Read triggers from triggers.log
with open(r'C:\Users\Homr\Documents\Paradox Interactive\Crusader Kings III\logs\triggers.log', 'r', encoding='utf-8', errors='ignore') as f:
    content = f.read()

# Parse trigger entries: each entry starts with "name - description" then has "Supported Scopes: ..."
# Also extract argument info from the description
entries = re.findall(r'^([a-z_][a-z0-9_]*) - (.*?)\n(?:.*?\n)*?Supported Scopes: ([^\n]+)', content, re.MULTILINE | re.DOTALL)

trigger_info = {}
for name, desc, scopes_str in entries:
    scopes = [s.strip() for s in scopes_str.split(',')]
    # Determine argument type from description
    arg_type = 'Boolean'  # default
    desc_lower = desc.lower()
    if 'value' in desc_lower or 'compare' in desc_lower or 'mult' in desc_lower or 'add' in desc_lower:
        # Check specific known types
        if name in ARG_TYPE_MAP:
            arg_type = ARG_TYPE_MAP[name]
        elif 'block' in desc_lower or 'trigger' in desc_lower:
            arg_type = 'Block'
        elif 'item' in desc_lower or 'key' in desc_lower:
            arg_type = 'Item'
        elif 'scope' in desc_lower:
            arg_type = 'Scope'
        else:
            arg_type = 'CompareValue'
    trigger_info[name] = (scopes, arg_type)

# Read triggers from triggers.rs  
with open(r'src\ck3\tables\triggers.rs', 'r', encoding='utf-8', errors='ignore') as f:
    content = f.read()

validator_triggers = set(re.findall(r'\(Scopes::[A-Za-z_:]+,\s*"([a-z_][a-z0-9_]*)"', content))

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
    scopes, arg_type = trigger_info[t]
    scope_codes = []
    for s in scopes:
        if s in SCOPE_MAP:
            scope_codes.append(SCOPE_MAP[s])
        else:
            scope_codes.append(f'Scopes::{s.capitalize()}')  # best guess
    scopes_str = ', '.join(scope_codes)
    print(f'    ({scopes_str}, "{t}", {arg_type}),')

print()
print('// === ITERATORS TO ADD ===')
for t in iterators:
    # For iterators, we need to determine from_scope and to_scope
    # Most any_X iterators go from some scope to another
    # We'll need to figure this out from triggers.log context
    print(f'    // {t} - need to determine scopes')