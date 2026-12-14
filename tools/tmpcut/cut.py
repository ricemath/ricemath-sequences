p = 'python/README.md'
t = open(p).read()
t = t.replace("The example prints this output:\n\n```text", "The example prints this output:\n```text")
open(p, 'w').write(t)
q = 'python/tests/test_readme.py'
s = open(q).read()
s = s.replace(r"```\n\n[^\n]*\n\n```text", r"```\n\n[^\n]*\n```text")
open(q, 'w').write(s)
