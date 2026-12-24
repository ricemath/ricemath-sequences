"""Check java/pom.xml (fields Maven Central needs, version of Cargo.toml) and maven.yml."""
import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

NS = "{http://maven.apache.org/POM/4.0.0}"


def check_pom(pom: str, cargo: str) -> str:
    """Check the pom fields and return its version."""
    root = ET.ElementTree().parse(pom)

    def get(tag: str) -> str:
        node = root.find(NS + tag)
        return node.text.strip() if node is not None and node.text else ""
    for tag in ("groupId", "artifactId", "version", "name", "description", "url"):
        assert get(tag), "pom has no " + tag
    assert get("groupId") == "com.ricemath"
    assert get("artifactId") == "ricemath-sequences"
    assert get("url") == "https://ricemath.com"
    assert len(root.findall(NS + "licenses/" + NS + "license")) == 2, "two licences"
    assert root.find(NS + "developers/" + NS + "developer") is not None, "developer"
    assert root.find(NS + "scm/" + NS + "url") is not None, "scm"
    assert root.find(NS + "dependencies") is None, "no dependency"
    m = re.search(r'^version\s*=\s*"([^"]+)"', Path(cargo).read_text(), re.MULTILINE)
    assert m, "no version in Cargo.toml"
    assert m.group(1) == get("version"), "pom version differs from Cargo.toml"
    return m.group(1)


def check_workflow(path: str) -> None:
    """Check that maven.yml pins its actions and publishes only on a v tag."""
    text = Path(path).read_text()
    uses = re.findall(r"^\s*-?\s*uses:\s*(\S+)", text, re.MULTILINE)
    assert uses, "no uses line"
    for u in uses:
        assert re.fullmatch(r"[\w.-]+/[\w./-]+@[0-9a-f]{40}", u), "not pinned: " + u
        assert not u.startswith("ricemath/"), "uses names a ricemath workflow: " + u
    assert "environment: maven-central" in text
    pub = text.split("publish:", 1)[1]
    assert re.search(
        r"^    if: github\.event_name == 'push' && startsWith\(github\.ref, 'refs/tags/v'\)$",
        pub, re.MULTILINE,
    ), "publish needs a push event and a v tag"
    assert "on:" in text
    assert "workflow_dispatch" in text
    assert re.search(r"tags:\s*\['v\*'\]", text), "tag trigger is v* only"


if __name__ == "__main__":
    v = check_pom(sys.argv[1], sys.argv[2])
    check_workflow(sys.argv[3])
    print("maven check ok, version " + v)
