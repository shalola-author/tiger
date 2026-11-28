import re

with open(r'out\check_103\vanilla_raw.txt', 'r', encoding='utf-8', errors='ignore') as f:
    content = f.read()

# Find all construction_time errors
pattern = r'error\(unknown-field\): unknown field `construction_time`'
matches = list(re.finditer(pattern, content))
print(f'Total construction_time errors: {len(matches)}')

# Show first few with context
for m in matches[:5]:
    start = max(0, m.start() - 200)
    end = min(len(content), m.end() + 200)
    print(content[start:end])
    print('---')