import re

# Read triggers from triggers.log
with open(r'C:\Users\Homr\Documents\Paradox Interactive\Crusader Kings III\logs\triggers.log', 'r', encoding='utf-8', errors='ignore') as f:
    content = f.read()

# Extract trigger names (lines starting with word characters followed by ' - ')
trigger_pattern = re.compile(r'^([a-z_][a-z0-9_]*) - ', re.MULTILINE)
log_triggers = set(m.group(1) for m in trigger_pattern.finditer(content))

# Read triggers from triggers.rs  
with open(r'src\ck3\tables\triggers.rs', 'r', encoding='utf-8', errors='ignore') as f:
    content = f.read()

# Extract trigger names from SCOPE_TRIGGER array
validator_triggers = set(re.findall(r'\(Scopes::[A-Za-z_:]+,\s*"([a-z_][a-z0-9_]*)"', content))

missing = log_triggers - validator_triggers
print(f'Log triggers: {len(log_triggers)}')
print(f'Validator triggers: {len(validator_triggers)}')
print(f'Missing triggers: {len(missing)}')
print()
print('First 100 missing triggers:')
for t in sorted(missing)[:100]:
    print(t)