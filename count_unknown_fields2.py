import re
from collections import Counter

with open(r'out\check_102\vanilla_raw.txt', 'r', encoding='utf-8', errors='ignore') as f:
    content = f.read()

# Find all unknown-field errors (not tokens)
pattern = r'error\(unknown-field\): unknown field `([^`]+)`'
matches = re.findall(pattern, content)
counter = Counter(matches)

print('Top 50 unknown fields (triggers/fields):')
for field, count in counter.most_common(50):
    print(f'{count:6d} {field}')

print(f'\nTotal unique fields: {len(counter)}')
print(f'Total unknown field errors: {sum(counter.values())}')