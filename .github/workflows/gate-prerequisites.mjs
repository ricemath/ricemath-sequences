import assert from "node:assert/strict";
import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import test from "node:test";

const gate = readFileSync(new URL("../../tools/gate.sh", import.meta.url), "utf8");
const tools = [
  "c++", "cargo", "cc", "clang-tidy", "cobc", "cppcheck", "dotnet", "g++", "gcc", "go",
  "gofumpt", "goimports", "java", "javac", "javadoc", "golangci-lint", "gnat", "gprbuild", "gprls", "aunit",
  "gnatformat", "gnatcheck", "gnatprove", "mh_lint", "mh_metric", "mh_style",
  "mkoctfile", "nm", "node", "octave", "perl", "perlcritic",
  "perltidy", "podchecker", "prove", "python3", "R", "Rscript", "ruff", "rustup", "staticcheck", "tsc",
];
const targets = ["thumbv7em-none-eabihf", "wasm32-unknown-unknown"];

function checkRelease(citation, zenodo) {
  const step = gate.match(/step "release files: CITATION\.cff and \.zenodo\.json"\n([\s\S]*?)\n(?=step ")/);
  assert.ok(step, "the gate must validate the release files");
  const root = mkdtempSync(join(tmpdir(), "gate-release-"));
  try {
    writeFileSync(join(root, "CITATION.cff"), citation);
    writeFileSync(join(root, ".zenodo.json"), zenodo);
    return spawnSync("/bin/bash", ["-euc", step[1]], {
      cwd: root, encoding: "utf8", timeout: 5_000,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

test("Given real release files, when the release step runs, then empty owner fields pass", () => {
  const citation = readFileSync(new URL("../../CITATION.cff", import.meta.url), "utf8");
  const zenodo = readFileSync(new URL("../../.zenodo.json", import.meta.url), "utf8");
  const result = checkRelease(citation, zenodo);
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

for (const field of ["doi", "orcid", "date-released"]) {
  test(`Given filled citation ${field}, when the release step runs, then it fails`, () => {
    const citation = readFileSync(new URL("../../CITATION.cff", import.meta.url), "utf8");
    const zenodo = readFileSync(new URL("../../.zenodo.json", import.meta.url), "utf8");
    const result = checkRelease(`${citation}\n${field}: "filled"\n`, zenodo);
    assert.ifError(result.error);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /release files:/);
  });
}

for (const field of ["doi", "publication_date", "orcid", "title", "license"]) {
  test(`Given invalid Zenodo ${field}, when the release step runs, then it fails`, () => {
    const citation = readFileSync(new URL("../../CITATION.cff", import.meta.url), "utf8");
    const zenodo = JSON.parse(readFileSync(new URL("../../.zenodo.json", import.meta.url), "utf8"));
    if (field === "orcid") zenodo.creators[0].orcid = "filled";
    else zenodo[field] = "filled";
    const result = checkRelease(citation, JSON.stringify(zenodo));
    assert.ifError(result.error);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /release files:/);
  });
}

test("Given explicit empty citation owner fields, when the release step runs, then it passes", () => {
  const citation = readFileSync(new URL("../../CITATION.cff", import.meta.url), "utf8");
  const zenodo = readFileSync(new URL("../../.zenodo.json", import.meta.url), "utf8");
  const result = checkRelease(`${citation}\norcid: ""\ndoi: ""\ndate-released: ""\n`, zenodo);
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

for (const invalid of ["malformed JSON", "missing title", "wrong version", "wrong license", "second creator orcid"]) {
  test(`Given ${invalid}, when the release step runs, then it fails`, () => {
    let citation = readFileSync(new URL("../../CITATION.cff", import.meta.url), "utf8");
    let zenodo = readFileSync(new URL("../../.zenodo.json", import.meta.url), "utf8");
    if (invalid === "malformed JSON") zenodo = "{";
    if (invalid === "missing title") citation = citation.replace(/^title:.*\n/m, "");
    if (invalid === "wrong version") citation = citation.replace("cff-version: 1.2.0", "cff-version: 1.1.0");
    if (invalid === "wrong license") citation = citation.replace('license: "MIT OR Apache-2.0"', 'license: "MIT"');
    if (invalid === "second creator orcid") {
      const data = JSON.parse(zenodo);
      data.creators.push({ name: "", orcid: "filled" });
      zenodo = JSON.stringify(data);
    }
    const result = checkRelease(citation, zenodo);
    assert.ifError(result.error);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /release files:/);
  });
}

test("Given CI, when its triggers, steps and actions are checked, then both events run the gate with pinned actions", () => {
  const workflow = readFileSync(new URL("./ci.yml", import.meta.url), "utf8");
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on:\n {2}push:\n {4}branches: \[main, 'dev-\*', 'release\/\*\*'\]\n {4}tags: \['\*\*'\]\n {2}pull_request:\n/m);
  assert.match(workflow, /^permissions:\n  contents: read$/m);
  assert.match(workflow, /^    runs-on: ubuntu-24\.04$/m);
  assert.doesNotMatch(workflow, /dtolnay\/rust-toolchain/);
  const commands = [
    "bash .github/workflows/gate-setup.sh",
    "node --test .github/workflows/gate-prerequisites.mjs",
    "nice -n 10 tools/gate.sh",
  ];
  let previous = -1;
  for (const command of commands) {
    const position = workflow.indexOf(command);
    assert.ok(position > previous, `missing or unordered command: ${command}`);
    previous = position;
  }
  const result = runGate({ workflow });
  assert.ifError(result.error);
  assert.equal(result.status, 73, result.stdout + result.stderr);
  assert.match(result.stdout, /workflow actions are pinned by full commit hash/);
  assert.doesNotMatch(result.stderr, /gate: ERROR:/);
});

test("Given the gate job, when its container and checkout are checked, then it uses the image by digest with a full checkout", () => {
  const workflow = readFileSync(new URL("./ci.yml", import.meta.url), "utf8");
  assert.match(workflow, /^    container:\n {6}image: ghcr\.io\/ricemath\/ricemath-gate@sha256:[0-9a-f]{64}$/m);
  assert.match(workflow, /^ {6}image: ghcr\.io\/ricemath\/ricemath-gate@sha256:a4e8213b5523a5cd964912e30b0a91e267bc463c813272a43bc2542c72945046$/m);
  assert.match(workflow, /uses: actions\/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7\.0\.1\n {8}with:\n {10}fetch-depth: 0\n/);
  assert.match(workflow, /^ {6}- run: git config --global --add safe\.directory "\$GITHUB_WORKSPACE"$/m);
  assert.doesNotMatch(workflow, /uses: actions\/setup-|rustup toolchain install|apt-get|npm install|pip install|go install/);
});

test("Given gate-setup.sh, when its commands are checked, then it installs no tool", () => {
  const setup = readFileSync(new URL("./gate-setup.sh", import.meta.url), "utf8");
  assert.doesNotMatch(setup, /apt-get|apt install|npm (install|i) |pip3? install|go install|rustup|sudo |gem install|cpanm|cpan |dotnet tool|alr /);
  assert.match(setup, /cargo fetch --locked --manifest-path "\$folder\/Cargo\.toml"/);
});

function runGate({ missing, rustupFails = false, workflow, module, component } = {}) {
  const root = mkdtempSync(join(tmpdir(), "gate-prerequisites-"));
  try {
    const bin = join(root, "bin");
    mkdirSync(bin);
    mkdirSync(join(root, "tools"));
    writeFileSync(join(root, "tools/gate.sh"), gate);
    for (const tool of tools) {
      if (tool === missing) continue;
      if (tool === "aunit") continue;
      let body = "exit 0";
      if (tool === "gprls") {
        body = missing === "aunit" ? "exit 1" : "exit 0";
      } else if (tool === "rustup") {
        body = rustupFails ? "exit 9" : `printf "%s\\n" ${targets.filter((target) => target !== missing).join(" ")}`;
      } else if (tool === "cargo") {
        const allowVersions = !missing && !rustupFails && !module;
        body = `if [[ "$2" == --version && ${allowVersions} == true ]]; then
  [[ "$1" != "${component ?? "none"}" ]]
  exit $?
fi
printf "%s\\n" "unexpected cargo invocation" >&2
exit 73`;
      } else if ((tool === "perl" && module === "perl") || (tool === "python3" && module === "python")) {
        body = "exit 1";
      }
      writeFileSync(join(bin, tool), `#!/bin/bash\n${body}\n`, { mode: 0o755 });
    }
    if (workflow !== undefined) {
      mkdirSync(join(root, ".github/workflows"), { recursive: true });
      writeFileSync(join(root, ".github/workflows/ci.yml"), workflow);
    }
    return spawnSync("/bin/bash", ["tools/gate.sh"], {
      cwd: root,
      env: { HOME: root, PATH: bin },
      encoding: "utf8",
      timeout: 5_000,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

function assertFailure(options, message) {
  const result = runGate(options);
  assert.ifError(result.error);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok(result.stderr.includes(`gate: ERROR: ${message}`), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
}

for (const tool of tools) {
  test(`Given no ${tool}, when the gate runs, then it fails before builds`, () => {
    assertFailure({ missing: tool }, `required tool ${tool} is not installed`);
  });
}
for (const target of targets) {
  test(`Given no ${target}, when the gate runs, then it fails before builds`, () => {
    assertFailure({ missing: target }, `required Rust target ${target} is not installed (rustup target add ${target})`);
  });
}
test("Given failing rustup, when the gate runs, then it reports target discovery failure", () => {
  assertFailure({ rustupFails: true }, "cannot list installed Rust targets");
});
for (const [module, message] of [["perl", "required Perl module Test2::V0 is missing"], ["python", "required Python module pytest is missing"]]) {
  test(`Given missing ${module} module, when the gate runs, then it fails before builds`, () => {
    assertFailure({ module }, message);
  });
}
for (const component of ["fmt", "clippy"]) {
  test(`Given missing ${component}, when the gate runs, then it fails before builds`, () => {
    assertFailure({ component }, `required Rust component ${component === "fmt" ? "rustfmt" : component} is not installed`);
  });
}
for (const action of [
  "actions/checkout@v4",
  `actions/checkout@${"a".repeat(39)} # v4`,
  `actions/checkout@${"a".repeat(41)} # v4`,
  `actions/checkout@${"g".repeat(40)} # v4`,
  `actions/checkout@${"a".repeat(40)}`,
]) {
  test(`Given invalid action ${action}, when the gate runs, then workflow validation fails`, () => {
    assertFailure({ workflow: `steps:\n  - uses: ${action}\n` }, "workflow action is not pinned by full commit hash");
  });
}
for (const workflow of [undefined, `steps:\n  - uses: actions/checkout@${"a".repeat(40)} # v4\n`, `steps:\n  - uses: owner/repo/path@${"B".repeat(40)} # v1\n`]) {
  test(`Given ${workflow === undefined ? "no workflows" : "a pinned action"}, when the gate runs, then workflow validation passes`, () => {
    const result = runGate({ workflow });
    assert.ifError(result.error);
    assert.equal(result.status, 73, result.stdout + result.stderr);
    assert.match(result.stdout, /workflow actions are pinned by full commit hash/);
    assert.match(result.stderr, /unexpected cargo invocation/);
    assert.doesNotMatch(result.stdout + result.stderr, /gate: ERROR:|SKIPPED|GATE GREEN/);
  });
}
test("Given the gate source, when skip paths are checked, then only repository file guards remain", () => {
  const skips = gate.split("\n").filter((line) => line.includes("SKIPPED"));
  assert.equal(skips.length, 3);
  assert.ok(skips.every((line) => /SKIPPED: (no (C|JavaScript) files|setuptools or wheel is not installed)/.test(line)));
  assert.doesNotMatch(gate, /\bhave(?:_go)?\b|if.*command -v cc|if.*rustup target list/);
});

test("Given no pytest config, when the gate runs Python tests, then the binding source is importable", () => {
  const invocation = gate.split("\n").find((line) => line.includes("python3 -m pytest "));
  assert.ok(invocation, "the gate must run the Python binding tests");
  const root = mkdtempSync(join(tmpdir(), "gate python import-"));
  try {
    mkdirSync(join(root, "python/tests"), { recursive: true });
    writeFileSync(join(root, "python/gate_import_probe.py"), "VALUE = 42\n");
    writeFileSync(join(root, "python/tests/test_import.py"),
      "from gate_import_probe import VALUE\n\ndef test_import():\n    assert VALUE == 42\n");
    const result = spawnSync("/bin/bash", ["-c", invocation], {
      cwd: root,
      env: { ...process.env, PYTHONPATH: "", PYTEST_ADDOPTS: "", PYTEST_PLUGINS: "", PYTEST_DISABLE_PLUGIN_AUTOLOAD: "1" },
      encoding: "utf8",
      timeout: 10_000,
    });
    assert.ifError(result.error);
    assert.equal(result.status, 0, result.stdout + result.stderr);
    assert.match(result.stdout, /1 passed/);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

function checkPackage(list, exitCode = 0) {
  const step = gate.match(/step "crates\.io package: file list and size"\n([\s\S]*?)\n(?=step ")/);
  assert.ok(step, "the gate must check the crates.io package");
  const root = mkdtempSync(join(tmpdir(), "gate-package-"));
  try {
    const bin = join(root, "bin");
    mkdirSync(bin);
    writeFileSync(join(root, "list.txt"), `${list.join("\n")}\n`);
    writeFileSync(join(bin, "cargo"), `#!/bin/bash\ncat "${join(root, "list.txt")}"\nexit ${exitCode}\n`, { mode: 0o755 });
    return spawnSync("/bin/bash", ["-euc", step[1]], {
      cwd: root, encoding: "utf8", timeout: 10_000,
      env: { ...process.env, PATH: `${bin}:${process.env.PATH}` },
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

function repositoryList() {
  const result = spawnSync("cargo", ["package", "--list", "--allow-dirty", "--offline"], {
    cwd: new URL("../..", import.meta.url), encoding: "utf8", timeout: 30_000,
  });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
  return result.stdout.split("\n").filter((line) => line.trim() !== "");
}

test("Given the package list of this repository, when the package step runs, then it passes", () => {
  const list = repositoryList();
  const result = checkPackage(list);
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, new RegExp(`^crates\\.io package: ${list.length} files, archive \\d+ bytes$`, "m"));
});

test("Given an extra path tools/gate.sh, when the package step runs, then it fails and names the path", () => {
  const result = checkPackage([...repositoryList(), "tools/gate.sh"]);
  assert.ifError(result.error);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /crates\.io package: path is not allowed in the package: tools\/gate\.sh/);
});

test("Given no LICENSE-MIT, when the package step runs, then it fails", () => {
  const result = checkPackage(repositoryList().filter((path) => path !== "LICENSE-MIT"));
  assert.ifError(result.error);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /crates\.io package: required path is not in the package: LICENSE-MIT/);
});

test("Given a failing cargo, when the package step runs, then it fails", () => {
  const result = checkPackage(["Cargo.toml"], 1);
  assert.ifError(result.error);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /crates\.io package: cargo package --list failed/);
});

function checkReleaseWorkflow(workflow) {
  assert.match(workflow, /^name: release$/m);
  assert.match(workflow, /^on:\n {2}push:\n {4}tags: \["v\*"\]\n {2}workflow_dispatch:\n/m,
    "a pushed v* tag and a manual start must start the workflow");
  assert.match(workflow, /^permissions:\n {2}contents: read\n/m);
  assert.doesNotMatch(workflow, /secrets\./, "the release workflow must not use a stored secret");
  const [, jobs] = workflow.split(/^jobs:\n/m);
  const [check, remaining] = jobs.split(/^ {2}publish-crate:\n/m);
  const publish = remaining?.split(/^ {2}\S/m)[0];
  assert.ok(publish, "the job publish-crate must exist");
  assert.match(check, /^ {2}check:\n {4}runs-on: ubuntu-24\.04$/m);
  assert.doesNotMatch(check, /id-token/, "id-token: write belongs only to the job publish-crate");
  assert.ok(!check.includes("tools/gate.sh"), "the check job must not run tools/gate.sh");
  for (const command of ["cargo fetch --locked", "cargo test --workspace --locked --release",
    "test \"$" + "{GITHUB_REF_NAME}\" = \"v$" + "{v}\"", "cargo package --locked"]) {
    assert.ok(check.includes(command), `check misses: ${command}`);
  }
  assert.match(publish, /^ {4}needs: check$/m, "publish-crate must need check");
  assert.match(publish, /^ {4}if: startsWith\(github\.ref, 'refs\/tags\/v'\)$/m,
    "publish-crate must run only for refs/tags/v");
  assert.match(publish, /^ {4}runs-on: ubuntu-24\.04$/m);
  assert.match(publish, /^ {4}environment: crates-io$/m, "the publish job must use the environment crates-io");
  assert.match(publish, /^ {4}permissions:\n {6}contents: read\n {6}id-token: write$/m,
    "publish-crate must have id-token: write");
  assert.match(publish, /^ {8}id: exists$/m);
  assert.ok(publish.includes("https://index.crates.io/") && publish.includes("LIB_CRATE_INDEX_PATH"));
  assert.match(publish, /^ {6}- run: cargo publish --locked\n {8}if: steps\.exists\.outputs\.found == 'false'\n {8}env:\n {10}CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\n(?= {6}- |$)/m,
    "the short-lived token must be in the conditional cargo publish step env");
  assert.equal(workflow.match(/CARGO_REGISTRY_TOKEN/g)?.length, 1, "the token is set in one step only");
  const uses = workflow.split("\n").filter((line) => /^\s*(-\s*)?uses:/.test(line));
  assert.ok(uses.length >= 4);
  for (const line of uses) assert.match(line, /@[0-9a-f]{40} # \S/);
}

test("Given the release workflow, when read, then it publishes only from a tag with trusted publishing", () => {
  checkReleaseWorkflow(readFileSync(new URL("./release.yml", import.meta.url), "utf8"));
});

const releaseMutations = [
  ["a stored token at job level", (w) => w.replace("  publish-crate:\n", "  publish-crate:\n    env:\n      CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n"), /must not use a stored secret/],
  ["a stored token in the publish step", (w) => w.replace("${{ steps.auth.outputs.token }}", "${{ secrets.CARGO_REGISTRY_TOKEN }}"), /must not use a stored secret/],
  ["id-token moved to the check job", (w) => w.replace("  check:\n    runs-on: ubuntu-24.04\n", "  check:\n    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n").replace("      contents: read\n      id-token: write\n    steps:", "      contents: read\n    steps:"), /id-token: write belongs only to the job publish-crate/],
  ["the environment removed", (w) => w.replace("    environment: crates-io\n", ""), /must use the environment crates-io/],
];
for (const [name, mutate, pattern] of releaseMutations) {
  test(`Given the release workflow with ${name}, when checked, then the workflow fails`, () => {
    const workflow = readFileSync(new URL("./release.yml", import.meta.url), "utf8");
    const mutated = mutate(workflow);
    assert.notEqual(mutated, workflow, "the mutation must change the workflow");
    assert.throws(() => checkReleaseWorkflow(mutated), pattern);
  });
}

test("the gate fails when a workflow names a retired macOS runner", () => {
  const gateText = gate.match(/step "workflows do not name retired macOS runners"\n([\s\S]*?)\n(?=step ")/);
  assert.ok(gateText, "the gate must check for retired macOS runners");
  const body = gateText[1];
  const run = (runner) => {
    const root = mkdtempSync(join(tmpdir(), "gate-runner-"));
    try {
      mkdirSync(join(root, ".github", "workflows"), { recursive: true });
      writeFileSync(join(root, ".github", "workflows", "wheels.yml"), `    runs-on: ${runner}\n`);
      const script = "fail() { printf 'gate: ERROR: %s\\n' \"$*\" >&2; exit 1; }\n" + body;
      return spawnSync("/bin/bash", ["-euc", script], {
        cwd: root, encoding: "utf8", timeout: 5_000,
      });
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  };
  for (const retired of ["macos-13", "macos-14"]) {
    const result = run(retired);
    assert.notEqual(result.status, 0, `${retired} must fail the gate`);
  }
  for (const current of ["macos-15-intel", "macos-15"]) {
    const result = run(current);
    assert.equal(result.status, 0, `${current} must pass the gate: ${result.stderr}`);
  }
});

// Run setup with shell functions so the audit cannot install or fetch anything.
function setupCommands(source) {
  const prelude = `
record() { printf '%s\\t' "$@"; printf '\\n'; }
sudo() { record "$@"; }
rustup() { record rustup "$@"; }
npm() { record npm "$@"; }
python3() { record python3 "$@"; }
go() { record go "$@"; }
cargo() { record cargo "$@"; }
alr() { record alr "$@"; }
`;
  const root = mkdtempSync(join(tmpdir(), "gate-setup-"));
  try {
    const directory = join(root, ".github/workflows");
    mkdirSync(directory, { recursive: true });
    const script = join(directory, "gate-setup.sh");
    writeFileSync(script, source);
    const result = spawnSync("/bin/bash", ["-euc", prelude + '\nsource "$1"', "setup-test", script], {
      encoding: "utf8", timeout: 5_000,
      env: { ...process.env, RICEMATH_JS_TOOLS: "/tmp/gate-js-tools" },
    });
    assert.ifError(result.error);
    assert.equal(result.status, 0, result.stderr);
    return result.stdout.trim().split("\n").map((line) => line.trim().split("\t"));
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

const setup = readFileSync(new URL("./gate-setup.sh", import.meta.url), "utf8");
const aptTools = {
  alire: ["alr"],
  gnat: ["gnat"],
  gprbuild: ["gprbuild", "gprls"],
  "libaunit22-dev": ["aunit"],
  binutils: ["nm"],
  "build-essential": ["c++", "cc", "g++", "gcc", "make"],
  "clang-tidy": ["clang-tidy"],
  cppcheck: ["cppcheck"],
  gnucobol: ["cobc"],
  "gcc-mingw-w64-x86-64": ["x86_64-w64-mingw32-gcc"],
  wine: ["wine"],
  wine64: [],
  "libperl-critic-perl": ["perlcritic"],
  "libtest2-suite-perl": ["Test2::V0"],
  perltidy: ["perltidy"],
  octave: ["octave"],
  "octave-dev": ["mkoctfile"],
  "r-base": ["R", "Rscript"],
  "r-base-dev": [],
  "r-cran-testthat": ["testthat"],
  "python3-pip": ["pip"],
  "python3-venv": ["venv"],
  "openjdk-25-jdk-headless": ["java", "javac", "javadoc"],
  "dotnet-sdk-10.0": ["dotnet"],
};
const alireTools = {
  gnatformat: ["gnatformat"],
  gnatcheck: ["gnatcheck"],
  gnatprove: ["gnatprove"],
};
const pipTools = {
  "ruff==0.17.6": ["ruff"],
  "pytest==9.2.0": ["pytest"],
  "miss_hit==0.9.44": ["mh_lint", "mh_metric", "mh_style"],
  "maturin==1.16.0": ["maturin"],
  "setuptools==78.1.1": ["setuptools"],
  "wheel==0.46.3": ["wheel"],
};
const npmTools = {
  "typescript@5.9.3": ["tsc", "typescript"],
  "eslint@9.39.5": ["eslint"],
  "prettier@3.10.1": ["prettier"],
  "typescript-eslint@8.74.0": ["typescript-eslint"],
  "@types/node@22.20.7": ["@types/node"],
};
const goTools = {
  "mvdan.cc/gofumpt@v0.8.0": ["gofumpt"],
  "golang.org/x/tools/cmd/goimports@v0.31.0": ["goimports"],
  "honnef.co/go/tools/cmd/staticcheck@v0.8.2": ["staticcheck"],
  "github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0": ["golangci-lint"],
};

function auditSetup(commands, source = gate) {
  const provided = new Set([
    // These commands are in ubuntu-24.04 or the pinned CI setup steps.
    "bash", "cargo", "rustup", "node", "npm", "go", "python3", "perl",
    "podchecker", "prove", "git", "awk", "basename", "cmp", "cp", "diff",
    "find", "grep", "mkdir", "mktemp", "rm", "sed", "sort", "tail", "tar", "nice",
  ]);
  function requireInstalls(prefix, packages) {
    for (const [name, names] of Object.entries(packages)) {
      const call = commands.find((args) => prefix.every((arg, i) => args[i] === arg)
        && args.includes(name));
      assert.ok(call, `setup misses ${names.join(", ") || name}: install ${name}`);
      for (const tool of names) provided.add(tool);
    }
  }
  assert.ok(commands.some((args) => args.join(" ") === "apt-get update"), "apt-get update");
  requireInstalls(["apt-get", "install", "-y", "--no-install-recommends"], aptTools);
  requireInstalls(["alr", "-n", "install"], alireTools);
  requireInstalls(["python3", "-m", "pip", "install"], pipTools);
  requireInstalls(["npm", "install", "--prefix", "/tmp/gate-js-tools"], npmTools);
  requireInstalls(["go", "install"], goTools);
  assert.ok(commands.some((args) => args.join(" ") === "npm install --global typescript@5.9.3"),
    "tsc must be available before the Excel PATH change");

  const required = [...source.matchAll(/require_tool ([\w+.-]+)/g)].map((match) => match[1]);
  for (const match of source.matchAll(/for tool in ([\s\S]*?); do\s*require_tool "\$tool"/g)) {
    required.push(...match[1].replaceAll("\\\n", " ").trim().split(/\s+/));
  }
  for (const tool of required) assert.ok(provided.has(tool), `setup misses gate tool ${tool}`);
  const modules = ["pip", "venv", "Test2::V0"];
  for (const match of source.matchAll(/python3 -c 'import ([\w, ]+)'/g)) {
    modules.push(...match[1].split(/,\s*/));
  }
  for (const module of modules) {
    assert.ok(provided.has(module), `setup misses module ${module}`);
  }
  const rustTargets = [...source.matchAll(/require_target ([\w-]+)/g)].map((match) => match[1]);
  rustTargets.push(source.match(/^XLL_TARGET=(\S+)$/m)[1]);
  for (const target of new Set(rustTargets)) {
    assert.ok(commands.some((args) => args[0] === "rustup" && args[1] === "target"
      && args[2] === "add" && args.includes(target)), `setup misses Rust target ${target}`);
  }
  // The root workspace and the separate pyo3 workspace have different lockfiles.
  const manifests = new Set(["Cargo.toml", ...[...source.replace(/^\s*#.*$/gm, "").matchAll(/--manifest-path ([\w/.-]+)/g)]
    .map((match) => match[1])]);
  for (const manifest of manifests) {
    assert.ok(commands.some((args) => args[0] === "cargo" && args[1] === "fetch"
      && args.includes("--locked") && (manifest === "Cargo.toml"
        ? !args.includes("--manifest-path")
        : args[args.indexOf("--manifest-path") + 1] === manifest)),
    `setup misses locked fetch for ${manifest}`);
  }
}

test("Given all gate prerequisites, when setup is audited, then tools, modules, targets and lockfiles are covered", () => {
  auditSetup(setupCommands(setup));
});

const omissions = [
  ...Object.keys(alireTools), ...Object.keys(aptTools), ...Object.keys(pipTools), ...Object.keys(npmTools),
  ...Object.keys(goTools), "thumbv7em-none-eabihf", "wasm32-unknown-unknown",
  "x86_64-pc-windows-gnu", "python/pyo3/Cargo.toml",
];
for (const name of omissions) {
  test(`Given setup without ${name}, when audited, then it fails and names the missing prerequisite`, () => {
    const commands = setupCommands(setup).map((args) => args.filter((arg) => arg !== name));
    assert.throws(() => auditSetup(commands), (error) => error.message.includes(name));
  });
}

test("Given a new gate tool, when setup has no provider, then the audit names it", () => {
  assert.throws(() => auditSetup(setupCommands(setup), `${gate}\nrequire_tool new-tool\n`),
    /setup misses gate tool new-tool/);
});


test("Given a new Python module, when setup has no provider, then the audit names it", () => {
  assert.throws(() => auditSetup(setupCommands(setup), `${gate}\npython3 -c 'import new_module'\n`),
    /setup misses module new_module/);
});

test("Given a new Rust target, when setup has no install, then the audit names it", () => {
  assert.throws(() => auditSetup(setupCommands(setup), `${gate}\nrequire_target new-target\n`),
    /setup misses Rust target new-target/);
});

test("Given a new Cargo manifest, when setup has no locked fetch, then the audit names it", () => {
  assert.throws(() => auditSetup(setupCommands(setup), `${gate}\ncargo build --manifest-path new/Cargo.toml\n`),
    /setup misses locked fetch for new\/Cargo.toml/);
});

for (const manifest of ["Cargo.toml", "capi/Cargo.toml"]) {
  test(`Given no fetch for ${manifest}, when setup is audited, then it names the manifest`, () => {
    const commands = setupCommands(setup).filter((args) => !(args[0] === "cargo"
      && args[1] === "fetch" && (manifest === "Cargo.toml"
        ? !args.includes("--manifest-path") : args.includes(manifest))));
    assert.throws(() => auditSetup(commands), (error) => error.message.includes(manifest));
  });
}

test("Given CI's Rust version, when setup runs, then targets and fetches use that version", () => {
  const commands = setupCommands(setup);
  const override = commands.findIndex((args) => args.join(" ") === "rustup override set 1.100.1");
  assert.ok(override >= 0, "setup must select CI's installed Rust version");
  for (const [index, args] of commands.entries()) {
    if (args[0] === "cargo" || (args[0] === "rustup" && args[1] === "target")) {
      assert.ok(index > override, "select the Rust version before targets and fetches");
    }
  }
});

test("Given release-ci.yml, when read, then each job tests the unpacked package", () => {
  const text = readFileSync(new URL("./release-ci.yml", import.meta.url), "utf8");
  const jobs = text.split(/^  (?=native:|musl:|emulated:)/m).slice(1);
  assert.equal(jobs.length, 3);
  for (const job of jobs) {
    assert.match(job, /cargo package --no-verify --allow-dirty --locked/);
    assert.match(job, /tar -xzf/);
  }
  const [native, musl, emulated] = jobs;
  assert.match(emulated, /cross test --release --target/);
  for (const job of [native, musl]) {
    assert.match(job, /expected exactly one \.crate file/);
  }
  assert.match(native, /cygpath -u/);
});
