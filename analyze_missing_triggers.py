import re

# Read triggers from triggers.log
with open(r'C:\Users\Homr\Documents\Paradox Interactive\Crusader Kings III\logs\triggers.log', 'r', encoding='utf-8', errors='ignore') as f:
    content = f.read()

# Parse trigger entries
entries = re.findall(r'^([a-z_][a-z0-9_]*) - (.*?)\n(?:.*?\n)*?Supported Scopes: ([^\n]+)', content, re.MULTILINE | re.DOTALL)

trigger_info = {}
for name, desc, scopes_str in entries:
    scopes = [s.strip() for s in scopes_str.split(',')]
    desc_lower = desc.lower()
    
    arg_type = 'Boolean'
    if 'value' in desc_lower or 'compare' in desc_lower or 'mult' in desc_lower or 'add' in desc_lower or '=' in desc:
        arg_type = 'CompareValue'
    elif 'block' in desc_lower or 'trigger' in desc_lower:
        arg_type = 'Block'
    elif 'item' in desc_lower or 'key' in desc_lower or 'definition' in desc_lower:
        arg_type = 'Item'
    elif 'scope' in desc_lower and 'supported scopes' not in desc_lower:
        arg_type = 'Scope'
    
    trigger_info[name] = (scopes, arg_type, desc[:100])

# Read existing triggers
with open(r'src\ck3\tables\triggers.rs', 'r', encoding='utf-8', errors='ignore') as f:
    fcontent = f.read()

validator_triggers = set(re.findall(r'\(Scopes::[A-Za-z_:]+,\s*"([a-z_][a-z0-9_]*)"', fcontent))

missing = set(trigger_info.keys()) - validator_triggers
regular_triggers = sorted([t for t in missing if not t.startswith(('any_', 'every_', 'random_'))])

print(f'Total missing regular triggers: {len(regular_triggers)}')
print()
print('Top 50 missing triggers:')
for t in regular_triggers[:50]:
    scopes, arg_type, desc = trigger_info[t]
    print(f'  {t}: scopes={scopes}, arg_type={arg_type}')