import re

with open(r'out\check_106\vanilla_raw.txt', 'r', encoding='utf-8', errors='ignore') as f:
    content = f.read()

# Check construction_time errors
pattern = r'error\(unknown-field\): unknown field `construction_time`'
matches = list(re.finditer(pattern, content))
print(f'construction_time errors: {len(matches)}')

# Check cost_gold
pattern = r'error\(unknown-field\): unknown field `cost_gold`'
matches = list(re.finditer(pattern, content))
print(f'cost_gold errors: {len(matches)}')

# Check ai_value
pattern = r'error\(unknown-field\): unknown field `ai_value`'
matches = list(re.finditer(pattern, content))
print(f'ai_value errors: {len(matches)}')

# Check can_construct
pattern = r'error\(unknown-field\): unknown field `can_construct`'
matches = list(re.finditer(pattern, content))
print(f'can_construct errors: {len(matches)}')

# Check can_construct_potential
pattern = r'error\(unknown-field\): unknown field `can_construct_potential`'
matches = list(re.finditer(pattern, content))
print(f'can_construct_potential errors: {len(matches)}')

# Check can_construct_showing_failures_only
pattern = r'error\(unknown-field\): unknown field `can_construct_showing_failures_only`'
matches = list(re.finditer(pattern, content))
print(f'can_construct_showing_failures_only errors: {len(matches)}')

# Check province_modifier
pattern = r'error\(unknown-field\): unknown field `province_modifier`'
matches = list(re.finditer(pattern, content))
print(f'province_modifier errors: {len(matches)}')

# Check next_building
pattern = r'error\(unknown-field\): unknown field `next_building`'
matches = list(re.finditer(pattern, content))
print(f'next_building errors: {len(matches)}')

# Check has_category
pattern = r'error\(unknown-field\): unknown field `has_category`'
matches = list(re.finditer(pattern, content))
print(f'has_category errors: {len(matches)}')