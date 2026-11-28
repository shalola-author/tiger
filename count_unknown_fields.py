import re
with open(r'out\check_74\vanilla_raw.txt', 'r', encoding='utf-8', errors='ignore') as f:
    content = f.read()

# Find all 'unknown field' (not token) errors
pattern = r'error\(unknown-field\): unknown field `([^`]+)`'
matches = re.findall(pattern, content)

from collections import Counter
counter = Counter(matches)

print('Top 50 unknown fields (not tokens):')
for field, count in counter.most_common(50):
    print(f'{count:6d} {field}')

print(f'\nTotal unique fields: {len(counter)}')
print(f'Total unknown field errors: {sum(counter.values())}')

# Also count total unknown-field errors
total_unknown_field = content.count('error(unknown-field)')
print(f'Total unknown-field errors: {total_unknown_field}')