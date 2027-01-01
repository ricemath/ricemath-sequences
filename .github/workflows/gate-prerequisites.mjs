import assert from "node:assert/strict";
import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import test from "node:test";

const gate = readFileSync(new URL("../../tools/gate.sh", import.meta.url), "utf8");
const tools = [
  "c++", "cargo", "cc", "clang-tidy", "cobc", "cppcheck", "dotnet", "g++", "gcc", "go",
  "gofumpt", "goimports", "java", "javac", "javadoc", "golangci-lint", "gprbuild", "gprls", "aunit",
  "gnatformat", "gnatcheck", "gnatprove", "mh_lint", "mh_metric", "mh_style",
  "mkoctfile", "nm", "node", "octave", "perl", "perlcritic",
  "perltidy", "podchecker", "prove", "python3", "R", "Rscript", "ruff", "rustup", "staticcheck", "tsc",
  "bash", "sh", "awk", "basename", "cat", "chmod", "cmp", "cp", "cut", "diff", "dirname", "env",
  "find", "git", "grep", "gzip", "jar", "ld", "ls", "make", "mkdir", "mktemp", "mv", "readlink", "rm",
  "rmdir", "sed", "sort", "tail", "tar", "tee", "touch", "uname", "gofmt", "rustc",
  "eslint", "prettier", "fpm", "gfortran", "kotlinc", "php", "swift", "swiftc", "maturin", "pkg-config",
  "x86_64-w64-mingw32-gcc", "wine",
];
const targets = ["thumbv7em-none-eabihf", "wasm32-unknown-unknown", "x86_64-pc-windows-gnu"];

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
  assert.match(workflow, /^ {6}image: ghcr\.io\/ricemath\/ricemath-gate@sha256:5557d1f9c22cd1d53578b69a0788a82005e1a154366be87cf82aa0eedaad706c$/m);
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
      if (tool === missing || (Array.isArray(missing) && missing.includes(tool))) continue;
      if (tool === "aunit") continue;
      let body = "exit 0";
      if (tool === "grep") {
        body = 'exec /usr/bin/grep "$@"';
      } else if (tool === "gprls") {
        body = missing === "aunit" ? "exit 1" : "exit 0";
      } else if (tool === "rustup") {
        body = rustupFails ? "exit 9" : `printf "%s\\n" ${targets.filter((target) => target !== missing).join(" ")}`;
      } else if (tool === "cargo") {
        body = `if [[ "$2" == --version ]]; then
  [[ "$1" != "${component ?? "none"}" ]]
  exit $?
fi
printf "%s\\n" "unexpected cargo invocation" >&2
exit 73`;
      } else if (tool === "perl" && module === "Test2::V0") {
        body = "exit 1";
      } else if (tool === "python3" && module) {
        body = `[[ "$*" != *"import ${module}"* ]]`;
      } else if (tool === "Rscript" && module) {
        body = `[[ "$*" != *"library(${module})"* ]]`;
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
  assert.ok(result.stderr.includes(options.workflow ? `gate: ERROR: ${message}` : `MISSING TOOL: ${message}`), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
}

for (const tool of tools) {
  test(`Given no ${tool}, when the gate runs, then it fails before builds`, () => {
    assertFailure({ missing: tool }, tool);
  });
}
for (const target of targets) {
  test(`Given no ${target}, when the gate runs, then it fails before builds`, () => {
    assertFailure({ missing: target }, target);
  });
}
test("Given failing rustup, when the gate runs, then it reports target discovery failure", () => {
  assertFailure({ rustupFails: true }, "rustup target list");
});
for (const [module, message] of ["Test2::V0", "pytest", "setuptools", "wheel", "pip", "venv", "ensurepip", "testthat", "codetools"].map((name) => [name, name])) {
  test(`Given missing ${module} module, when the gate runs, then it fails before builds`, () => {
    assertFailure({ module }, message);
  });
}
for (const component of ["fmt", "clippy"]) {
  test(`Given missing ${component}, when the gate runs, then it fails before builds`, () => {
    assertFailure({ component }, component === "fmt" ? "rustfmt" : component);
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
  const lint = readFileSync(new URL("../../tools/lint.sh", import.meta.url), "utf8");
  const sources = `${gate}\n${lint}`;
  const skips = sources.split("\n").filter((line) => line.includes("SKIPPED"));
  assert.equal(skips.length, 0);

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

// gate-setup.sh fetches only what this repository needs; the shared gate image provides every tool.
const setup = readFileSync(new URL("./gate-setup.sh", import.meta.url), "utf8");
const forbiddenSetup = /apt-get|apt install|npm (install|i) |pip3? install|go install|rustup|sudo |gem install|cpanm|cpan |dotnet tool|alr /;

test("Given gate-setup.sh, when its commands are audited, then it installs no tool", () => {
  assert.doesNotMatch(setup.replace(/^\s*#.*$/gm, ""), forbiddenSetup);
});

test("Given the tracked Cargo.lock files, when gate-setup.sh is read, then each folder gets a locked fetch", () => {
  assert.match(setup, /for lock in \$\(git ls-files '\*Cargo\.lock'\); do/);
  assert.match(setup, /folder=\$\(dirname "\$lock"\)/);
  assert.match(setup, /cargo fetch --locked --manifest-path "\$folder\/Cargo\.toml"/);
});

test("Given a tool installation added to gate-setup.sh, when it is audited, then the audit fails", () => {
  assert.match(`${setup}\nsudo apt-get install -y cppcheck\n`, forbiddenSetup);
  assert.match(`${setup}\npip3 install ruff\n`, forbiddenSetup);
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

test("Given several absent tools, when preflight runs, then all are named before builds", () => {
  const result = runGate({ missing: ["cc", "node", "maturin"] });
  assert.equal(result.status, 1, result.stdout + result.stderr);
  for (const name of ["cc", "node", "maturin"]) {
    assert.ok(result.stderr.includes(`MISSING TOOL: ${name}`), result.stderr);
  }
  assert.doesNotMatch(result.stdout + result.stderr, /unexpected cargo invocation|GATE GREEN/);
});

for (const [file, tool] of [["kotlin/gate.sh", "kotlinc"], ["php/gate.sh", "php"],
  ["swift/gate.sh", "swift"], ["vb/gate.sh", "dotnet"],
  ["csharp/pack.sh", "dotnet"], ["cobol/build.sh", "cobc"],
  ["fortran/check.sh", "fpm"], ["fortran/check.sh", "gfortran"]]) {
  test(`Given no ${tool}, when ${file} checks prerequisites, then it fails`, () => {
    const source = readFileSync(new URL(`../../${file}`, import.meta.url), "utf8");
    const line = source.split("\n").find((line) => line.startsWith(`command -v ${tool} `));
    assert.ok(line, `${file} needs a prerequisite check`);
    // Only the prerequisite check runs; shell startup files must not affect its PATH or output.
    const result = spawnSync("/bin/bash", ["--noprofile", "--norc", "-euc", line], {
      env: { PATH: "" }, encoding: "utf8", timeout: 5_000,
    });
    assert.ifError(result.error);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.equal(result.stderr, `MISSING TOOL: ${tool}\n`);
    assert.doesNotMatch(source, /SKIPPED/);
  });
}

test("Given maturin only as a program, when prerequisites are read, then its Python module is optional", () => {
  const preflight = gate.split("\npython3 -I tools/parts.py --write", 1)[0];
  assert.match(preflight, /\bmaturin\b/);
  assert.doesNotMatch(preflight, /python:(maturin|build)\b/);
  const install = readFileSync(new URL("../../tools/python/sdist_install_check.sh", import.meta.url), "utf8");
  assert.match(install, /else[\s\S]*maturin build/);
});
