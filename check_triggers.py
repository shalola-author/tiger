import re

# Read triggers from triggers.log
with open(r'C:\Users\Homr\Documents\Paradox Interactive\Crusader Kings III\logs\triggers.log', 'r', encoding='utf-8', errors='ignore') as f:
    content = f.read()

# Parse each trigger entry with full description
# Format: name - description\n\nSupported Scopes: scopes
entries = re.findall(r'^([a-z_][a-z0-9_]*) - (.*?)\n(?:.*?\n)*?Supported Scopes: ([^\n]+)', content, re.MULTILINE | re.DOTALL)

trigger_info = {}
for name, desc, scopes_str in entries:
    scopes = [s.strip() for s in scopes_str.split(',')]
    desc_lower = desc.lower()
    
    # Determine argument type from description
    if 'traits:' in desc_lower and ('<' in desc or '>' in desc or '=' in desc):
        arg_type = 'CompareValue'
    elif 'value =' in desc_lower or 'value is' in desc_lower or 'value of' in desc_lower:
        arg_type = 'CompareValue'
    elif 'block' in desc_lower or 'trigger' in desc_lower:
        arg_type = 'Block'
    elif 'item' in desc_lower or 'key' in desc_lower or 'definition' in desc_lower:
        arg_type = 'Item'
    elif 'scope' in desc_lower and 'supported scopes' not in desc_lower:
        arg_type = 'Scope'
    else:
        # Default to Boolean for simple yes/no triggers
        arg_type = 'Boolean'
    
    trigger_info[name] = (scopes, arg_type, desc[:100])

# Read existing triggers
with open(r'src\ck3\tables\triggers.rs', 'r', encoding='utf-8', errors='ignore') as f:
    fcontent = f.read()

validator_triggers = set(re.findall(r'\(Scopes::[A-Za-z_:]+,\s*"([a-z_][a-z0-9_]*)"', fcontent))

missing = set(trigger_info.keys()) - validator_triggers
regular_triggers = sorted([t for t in missing if not t.startswith(('any_', 'every_', 'random_'))])

# Check some specific triggers
check_triggers = ['prosperity_level', 'prosperity_rate', 'prosperity_rate_modifier', 'province_size_level', 'total_monthly_tax_income', 'is_trade_monopoly_for_trade_good_category', 'has_category', 'can_construct', 'construction_time', 'cost_gold', 'districts', 'district_level_requirement', 'market_modifier', 'province_government_modifier', 'province_size', 'spline_asset_id']

print("Check triggers from triggers.log:")
for t in check_triggers:
    if t in trigger_info:
        scopes, arg_type, desc = trigger_info[t]
        print(f'  {t}: scopes={scopes}, arg_type={arg_type}, desc={desc}')
    else:
        print(f'  {t}: NOT FOUND in triggers.log')

print(f'\nTotal triggers in log: {len(trigger_info)}')
print(f'Total in validator: {len(validator_triggers)}')
print(f'Missing regular triggers: {len(regular_triggers)}')

# Show first 20 missing with their types
print('\nFirst 20 missing triggers with arg types:')
for t in regular_triggers[:20]:
    scopes, arg_type, desc = trigger_info[t]
    print(f'  {t}: scopes={scopes}, arg_type={arg_type}')