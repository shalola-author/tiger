import re

# Read triggers from triggers.log
with open(r'C:\Users\Homr\Documents\Paradox Interactive\Crusader Kings III\logs\triggers.log', 'r', encoding='utf-8', errors='ignore') as f:
    content = f.read()

# Parse trigger entries: each entry starts with "name - description" then has "Supported Scopes: ..."
entries = re.findall(r'^([a-z_][a-z0-9_]*) - .*?\n(?:.*?\n)*?Supported Scopes: ([^\n]+)', content, re.MULTILINE)

trigger_info = {}
for name, scopes_str in entries:
    scopes = [s.strip() for s in scopes_str.split(',')]
    trigger_info[name] = scopes

# Read triggers from triggers.rs  
with open(r'src\ck3\tables\triggers.rs', 'r', encoding='utf-8', errors='ignore') as f:
    content = f.read()

validator_triggers = set(re.findall(r'\(Scopes::[A-Za-z_:]+,\s*"([a-z_][a-z0-9_]*)"', content))

missing = set(trigger_info.keys()) - validator_triggers

# Separate iterators (any_, every_, random_) from regular triggers
iterators = [t for t in missing if t.startswith(('any_', 'every_', 'random_'))]
regular_triggers = [t for t in missing if not t.startswith(('any_', 'every_', 'random_'))]

print(f'Total triggers in log: {len(trigger_info)}')
print(f'Total triggers in validator: {len(validator_triggers)}')
print(f'Missing triggers: {len(missing)}')
print(f'  - Iterators (any_/every_/random_): {len(iterators)}')
print(f'  - Regular triggers: {len(regular_triggers)}')
print()
print('Missing regular triggers (first 100):')
for t in sorted(regular_triggers)[:100]:
    scopes = trigger_info[t]
    print(f'  {t}: {scopes}')