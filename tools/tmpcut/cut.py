import re
p = 'python/README.md'
t = open(p).read()
t = re.sub(r"  - An argument that is not an `int` raises `TypeError`\. An `int` outside the limits of its type raises `OverflowError`\.\n", "", t)
t = re.sub(r"(\n### `\w+`)\n\n", r"\1\n", t)
t = t.replace("- **Example:**\n\n```python", "- **Example:**\n```python")
open(p, 'w').write(t)
