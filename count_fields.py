import re
from collections import Counter

with open(r'out\check_111\vanilla_raw.txt', 'r', encoding='utf-8', errors='ignore') as f:
    lines = f.readlines()

field_counts = Counter()
for i, line in enumerate(lines):
    if 'error(unknown-field): unknown field' in line and 'token' not in line:
        match = re.search(r'unknown field `([^`]+)`', line)
        if match:
            field = match.group(1)
            field_counts[field] += 1

print('Top unknown fields:')
for field, count in field_counts.most_common(30):
    print(f'  {count:6d} {field}')