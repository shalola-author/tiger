import re
from collections import Counter

with open(r'out\check_62\vanilla_raw.txt', 'r', encoding='utf-8', errors='ignore') as f:
    content = f.read()

# Find all unknown field errors
pattern = r'error\(unknown-field\): unknown field `([^`]+)`'
matches = re.findall(pattern, content)
counter = Counter(matches)

print('Top 50 unknown fields:')
for field, count in counter.most_common(50):
    print(f'{count:6d} {field}')