import re
with open(r'out\check_74\vanilla_raw.txt', 'r', encoding='utf-8', errors='ignore') as f:
    content = f.read()

# Find all 'unknown token' errors
pattern = r'error\(unknown-field\): unknown token `([^`]+)`'
matches = re.findall(pattern, content)

from collections import Counter
counter = Counter(matches)

print('Top 50 unknown tokens:')
for token, count in counter.most_common(50):
    print(f'{count:6d} {token}')

print(f'\nTotal unique tokens: {len(counter)}')
print(f'Total unknown token errors: {sum(counter.values())}')