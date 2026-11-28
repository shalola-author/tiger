import re

# Read triggers from log
with open(r'G:\Modding\xTiger Update\xTiger\all_triggers.txt', 'r') as f:
    log_triggers = set()
    for line in f:
        line = line.strip()
        if line and not line.startswith('(') and not line.startswith('Does not') and not line.startswith('Only the') and not line.startswith('Functionally') and not line.startswith('This script') and not line.startswith('All options') and not line.startswith('Relative'):
            log_triggers.add(line)

# Read triggers from triggers.rs
with open(r'G:\Modding\xTiger Update\xTiger\src\ck3\tables\triggers.rs', 'r') as f:
    content = f.read()
    # Find all trigger names in the SCOPE_TRIGGER array
    # They look like: (Scopes::Character, "trigger_name", ...)
    validator_triggers = set(re.findall(r'\(Scopes::[A-Za-z_:.]+, "([a-z_][a-z0-9_]*)"', content))

print(f'Log triggers: {len(log_triggers)}')
print(f'Validator triggers: {len(validator_triggers)}')

missing = log_triggers - validator_triggers
print(f'Missing triggers: {len(missing)}')

# Show first 50 missing
for t in sorted(missing)[:50]:
    print(t)

with open(r'G:\Modding\xTiger Update\xTiger\missing_triggers.txt', 'w') as f:
    for t in sorted(missing):
        f.write(t + '\n')