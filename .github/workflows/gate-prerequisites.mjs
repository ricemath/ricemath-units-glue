// Regression tests of the prerequisite block and the workflow pin step of tools/gate.sh.
// Each case runs a copy of the gate with a PATH that holds only stub tools.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { chmodSync, copyFileSync, mkdirSync, readdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { after, describe, it } from "node:test";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const gateSource = resolve(here, "..", "..", "tools", "gate.sh");

const source = readFileSync(gateSource, "utf8");
const TOOLS = source.slice(source.indexOf("\nrequire_tools ") + 1).split("\n\n")[0].replaceAll("\\", "").split(/\s+/).slice(1).filter(Boolean);
const TARGETS = ["thumbv7em-none-eabihf", "wasm32-unknown-unknown", "x86_64-pc-windows-gnu"];
const SHEBANG = "#!/bin/bash\n";

const roots = [];
after(() => {
  for (const r of roots) rmSync(r, { recursive: true, force: true });
});

function stubBody(tool, targets, rustupFails) {
  if (tool === "cargo") {
    return (
      'if [ "$2" = "--version" ] && { [ "$1" = fmt ] || [ "$1" = clippy ]; }; then echo "$1 stub"; exit 0; fi\n' +
      "echo 'unexpected cargo invocation'\nexit 73\n"
    );
  }
  if (tool === "rustup") {
    return rustupFails ? "exit 9\n" : targets.map((t) => `echo ${t}\n`).join("");
  }
  return "exit 0\n";
}

// Runs the gate in a fresh repository copy. `missing` is a tool left out of the stubs.
function runGate({ missing = null, targets = TARGETS, rustupFails = false, workflows = {}, missingModules = [], cargoMissing = null, gnatcheckInHome = false } = {}) {
  const root = mkdtempSync(join(tmpdir(), "gate-prereq-"));
  roots.push(root);
  const bin = join(root, "bin");
  const home = join(root, "home");
  const repo = join(root, "repo");
  for (const d of [bin, home, join(repo, "tools"), join(repo, ".github", "workflows")]) {
    mkdirSync(d, { recursive: true });
  }
  // Run only prerequisite and pin checks, never the whole gate.
  const prefix = source.slice(0, source.indexOf("\n# A review names"));
  const pinStep = source.match(/step "workflow actions are pinned by full commit hash"\n[\s\S]*?shopt -u nullglob/)[0];
  writeFileSync(join(repo, "tools", "gate.sh"), prefix + "\n" + pinStep +
    '\nfail "could not make a temporary folder for the package test"\n');
  const js = join(home, ".local/share/ricemath-js-tools/node_modules");
  for (const module of ["typescript-eslint", "@types/node"]) {
    if (!missingModules.includes(module)) mkdirSync(join(js, module), { recursive: true });
  }
  for (const tool of TOOLS) {
    if ([missing].flat().includes(tool)) continue;
    const path = join(bin, tool);
    let body = stubBody(tool, targets, rustupFails);
    if (cargoMissing && tool === "cargo") body = `if [ "$1" = "${cargoMissing}" ]; then exit 1; fi\n` + body;
    for (const module of missingModules) {
      body = `case "$*" in *"${module}"*) exit 1 ;; esac\n` + body;
    }
    writeFileSync(path, SHEBANG + body);
    chmodSync(path, 0o755);
  }
  if (gnatcheckInHome) {
    const folder = join(home, ".local/opt/gnatcheck/gate-bin");
    mkdirSync(folder, { recursive: true });
    writeFileSync(join(folder, "gnatcheck"), SHEBANG + "exit 0\n");
    chmodSync(join(folder, "gnatcheck"), 0o755);
  }
  for (const [name, text] of Object.entries(workflows)) {
    writeFileSync(join(repo, ".github", "workflows", name), text);
  }
  const result = spawnSync("/bin/bash", [join(repo, "tools", "gate.sh")], {
    env: { HOME: home, PATH: bin },
    encoding: "utf8",
  });
  return { status: result.status, out: `${result.stdout}${result.stderr}` };
}

function assertRefused(result, message) {
  assert.equal(result.status, 1, result.out);
  assert.ok(result.out.includes(message), result.out);
  assert.ok(!result.out.includes("SKIPPED"), result.out);
  assert.ok(!result.out.includes("GATE GREEN"), result.out);
  assert.ok(!result.out.includes("unexpected cargo invocation"), result.out);
}

// Given the gate job, when read, then it runs in the shared gate image with a full checkout and safe.directory.
// The image provides every tool, so the setup installs none; the tests that prove a missing tool fails stay below.
describe("gate job runs in the shared image", () => {
  const workflow = readFileSync(join(here, "ci.yml"), "utf8");
  const DIGEST = "sha256:ad930e5e98f76171649eafdd00cad7a1fdb547d96f7a3e5f65a85d20c2404bc9";
  it("the job uses the image by its sha256 digest", () => {
    assert.ok(workflow.includes(`image: ghcr.io/ricemath/ricemath-gate@${DIGEST}`));
    assert.match(workflow, /^ {6}image: ghcr\.io\/ricemath\/ricemath-gate@sha256:[0-9a-f]{64}$/m);
  });
  it("the checkout has fetch-depth 0", () => {
    assert.match(workflow, /uses: actions\/checkout@[0-9a-f]{40} # v\d+\.\d+\.\d+\n\s+with:\n\s+fetch-depth: 0\n/);
  });
  it("the safe.directory line is there", () => {
    assert.ok(workflow.includes('git config --global --add safe.directory "$GITHUB_WORKSPACE"'));
  });
  it("the job runs the gate after the setup and the prerequisites", () => {
    const setup = workflow.indexOf("bash .github/workflows/gate-setup.sh");
    const prerequisites = workflow.indexOf("node --test .github/workflows/gate-prerequisites.mjs");
    const gate = workflow.indexOf("nice -n 10 tools/gate.sh");
    assert.ok(setup > 0 && setup < prerequisites && prerequisites < gate);
  });
  it("no step installs a language or a tool", () => {
    assert.ok(!/setup-(node|go|python)|rustup toolchain install|apt-get|cpanm/.test(workflow));
  });
});

// Given the gate setup, when read, then it installs no tool and only fetches the crates of each Cargo.lock.
describe("gate-setup.sh installs no tool", () => {
  const setup = readFileSync(join(here, "gate-setup.sh"), "utf8");
  const lines = setup.split("\n").filter((line) => line.trim() && !line.trimStart().startsWith("#"));
  it("no line installs a tool or a package", () => {
    const install = /\b(apt-get|apt|dnf|yum|brew|pip3?|npm|cpanm|go install|cargo install|rustup|gem|sudo|curl|wget)\b/;
    for (const line of lines) assert.ok(!install.test(line), `installs a tool: ${line}`);
  });
  it("the only command is cargo fetch of each tracked Cargo.lock", () => {
    assert.ok(setup.includes("git ls-files '*Cargo.lock'"));
    assert.ok(setup.includes('cargo fetch --locked --manifest-path "$folder/Cargo.toml"'));
    const commands = lines.filter((line) => !/^(#!|set |cd |for |done$|folder=|cargo fetch)/.test(line.trim()));
    assert.deepEqual(commands, []);
  });
});

describe("missing tool", () => {
  for (const tool of TOOLS) {
    it(`${tool} missing`, () => {
      assertRefused(runGate({ missing: tool }), `MISSING TOOL: ${tool}`);
    });
  }
});

describe("missing Rust target", () => {
  for (const target of TARGETS) {
    it(`${target} missing`, () => {
      const others = TARGETS.filter((t) => t !== target);
      assertRefused(
        runGate({ targets: others }),
        `MISSING TOOL: Rust target ${target}`,
      );
    });
  }
  it("rustup fails", () => {
    assertRefused(runGate({ rustupFails: true }), "MISSING TOOL: Rust target thumbv7em-none-eabihf");
  });
});

describe("all missing dependencies are reported", () => {
  it("names several missing programs together before steps", () => {
    const r = runGate({ missing: ["gcc", "dotnet", "gnatprove"] });
    for (const name of ["gcc", "dotnet", "gnatprove"]) assertRefused(r, `MISSING TOOL: ${name}`);
    assert.ok(!r.out.includes("== "), r.out);
  });
  for (const module of ["Test2::V0", "pytest", "numpy", "pandas", "testthat", "codetools", "ffi", "aunit", "typescript-eslint", "@types/node"]) {
    it(`missing module ${module} fails`, () => {
      assertRefused(runGate({ missingModules: [module] }), module === "aunit" ? "MISSING TOOL: AUnit" : module);
    });
  }
  for (const tool of ["fmt", "clippy"]) {
    it(`missing cargo ${tool} fails`, () => assertRefused(runGate({ cargoMissing: tool }), `MISSING TOOL: cargo ${tool}`));
  }
  it("finds gnatcheck in its dedicated folder", () => {
    const r = runGate({ missing: "gnatcheck", gnatcheckInHome: true });
    assert.ok(!r.out.includes("MISSING TOOL:"), r.out);
    assert.ok(r.out.includes("workflow actions are pinned"), r.out);
  });
  it("needs the maturin executable without importing its module or build", () => {
    const prefix = source.slice(0, source.indexOf("\n# A review names"));
    assert.ok(TOOLS.includes("maturin"));
    assert.ok(!/import (maturin|build)/.test(prefix));
  });
});

// Given gate scripts, when inspected, then no missing-tool path reports a skipped check.
describe("gate checks never skip missing tools", () => {
  it("gate, parts and called shell scripts have no SKIPPED lines", () => {
    const root = resolve(here, "..", "..");
    const files = ["tools/gate.sh", "tools/lint.sh", "tools/kotlin_gate.sh", "tools/php_gate.sh",
      "tools/swift_gate.sh", "tools/vb_gate.sh", "tools/python/sdist_install_check.sh",
      ...readdirSync(join(root, "tools/gate.d")).filter((name) => name.endsWith(".sh")).map((name) => `tools/gate.d/${name}`)];
    for (const file of files) assert.ok(!readFileSync(join(root, file), "utf8").includes("SKIPPED"), file);
  });
  for (const absent of [["soffice"], ["unopkg"], ["soffice", "unopkg"]]) {
    it(`LibreOffice reports missing ${absent.join(" and ")}`, () => {
      const script = `import runpy
from unittest.mock import patch
helpers = runpy.run_path("libreoffice/tests/soffice_test.py")
with patch.object(helpers["shutil"], "which", side_effect=lambda name: None if name in ${JSON.stringify(absent)} else "/unused/" + name):
    raise SystemExit(helpers["main"]([]))
`;
      const result = spawnSync("python3", ["-c", script], { cwd: resolve(here, "..", ".."), encoding: "utf8" });
      assert.equal(result.status, 1, result.stdout + result.stderr);
      for (const name of absent) assert.ok(result.stdout.includes(`MISSING TOOL: ${name}`), result.stdout + result.stderr);
    });
  }
});

describe("workflow pin step", () => {
  const hash = "0123456789abcdef0123456789abcdef01234567";
  it("an unpinned uses line fails", () => {
    const r = runGate({ workflows: { "ci.yml": "steps:\n  - uses: actions/checkout@v4\n" } });
    assert.equal(r.status, 1, r.out);
    assert.ok(r.out.includes("not pinned by a full commit hash"), r.out);
    assert.ok(!r.out.includes("GATE GREEN"), r.out);
  });
  it("a pinned uses line passes the step", () => {
    const r = runGate({ workflows: { "ci.yml": `steps:\n  - uses: actions/checkout@${hash} # v4\n` } });
    assert.ok(!r.out.includes("not pinned"), r.out);
    assert.ok(r.out.includes("workflow actions are pinned by full commit hash"), r.out);
    // The stub python3 makes no temporary folder: the gate stops at the package test step after the pin step.
    assert.equal(r.status, 1, r.out);
    assert.ok(r.out.includes("could not make a temporary folder for the package test"), r.out);
  });
  it("a folder without a workflow passes the step", () => {
    const r = runGate();
    assert.ok(!r.out.includes("not pinned"), r.out);
    assert.equal(r.status, 1, r.out);
    assert.ok(r.out.includes("could not make a temporary folder for the package test"), r.out);
  });
});

// Given the gate's cross targets, when toolchain setup runs, then each must be requested for installation.
describe("toolchain prerequisites", () => {
  it("declares every required Rust target", () => {
    const toolchain = readFileSync(resolve(here, "..", "..", "rust-toolchain.toml"), "utf8");
    const targets = toolchain.match(/^targets\s*=\s*\[([^\]]*)\]/m);
    assert.ok(targets, "rust-toolchain.toml must declare the gate's required targets");
    const declared = Array.from(targets[1].matchAll(/"([^"\n]+)"/g), (match) => match[1]);
    for (const target of TARGETS) assert.ok(declared.includes(target), `missing toolchain target ${target}`);
  });
});

// Given release files, when the actual gate step runs, then empty owner fields pass and filled fields fail.
describe("release files", () => {
  const project = resolve(here, "..", "..");
  const citation = readFileSync(join(project, "CITATION.cff"), "utf8");
  function releaseStep(cff = citation, zenodoText = null) {
    const root = mkdtempSync(join(tmpdir(), "gate-release-"));
    roots.push(root);
    writeFileSync(join(root, "CITATION.cff"), cff);
    if (zenodoText === null) {
      copyFileSync(join(project, ".zenodo.json"), join(root, ".zenodo.json"));
    } else {
      writeFileSync(join(root, ".zenodo.json"), zenodoText);
    }
    const source = readFileSync(gateSource, "utf8");
    const step = source.match(/step "release files: CITATION\.cff and \.zenodo\.json"\n([\s\S]*?)(?=\nstep ")/);
    assert.ok(step, "the gate must validate release files");
    return spawnSync("/bin/bash", ["-e", "-c", step[1]], { cwd: root, encoding: "utf8" });
  }
  it("real release files pass", () => {
    const r = releaseStep();
    assert.equal(r.status, 0, r.stdout + r.stderr);
  });
  it("a filled CFF doi fails", () => {
    const r = releaseStep(`${citation}\ndoi: "10.0000/test"\n`);
    assert.notEqual(r.status, 0);
    assert.match(r.stderr, /doi/);
  });
  it("a filled Zenodo doi fails", () => {
    const zenodo = JSON.parse(readFileSync(join(project, ".zenodo.json"), "utf8"));
    zenodo.doi = "10.0000/test";
    const r = releaseStep(citation, JSON.stringify(zenodo));
    assert.notEqual(r.status, 0);
    assert.match(r.stderr, /doi/);
  });
  for (const field of ["orcid", "date-released"]) {
    it(`a filled CFF ${field} fails`, () => {
      const r = releaseStep(`${citation}\n  ${field}: "filled"\n`);
      assert.notEqual(r.status, 0);
      assert.match(r.stderr, new RegExp(field));
    });
  }
  it("explicitly empty CFF owner fields pass", () => {
    const r = releaseStep(`${citation}\ndoi: ""\ndate-released: ""\n  orcid: ""\n`);
    assert.equal(r.status, 0, r.stderr);
  });
  for (const [field, value] of [
    ["title", "different"], ["license", "different"], ["publication_date", "filled"],
    ["creators", [{ name: "Test", orcid: "filled" }]],
    ["creators", [{ name: "Test", orcid: "" }, { name: "Test", orcid: "filled" }]],
    ["creators", []], ["doi", null],
  ]) {
    it(`invalid Zenodo ${field}: ${JSON.stringify(value)} fails`, () => {
      const zenodo = JSON.parse(readFileSync(join(project, ".zenodo.json"), "utf8"));
      zenodo[field] = value;
      const r = releaseStep(citation, JSON.stringify(zenodo));
      assert.notEqual(r.status, 0);
      assert.match(r.stderr, /release files:/);
    });
  }
  it("malformed JSON fails", () => {
    assert.notEqual(releaseStep(citation, "{").status, 0);
  });
  for (const [field, value] of [["cff-version", "1.1.0"], ["license", '"different"'], ["title", '""']]) {
    it(`invalid CFF ${field} fails`, () => {
      const cff = citation.replace(new RegExp(`^${field}:.*$`, "m"), `${field}: ${value}`);
      const r = releaseStep(cff);
      assert.notEqual(r.status, 0);
      assert.match(r.stderr, /release files:/);
    });
  }
});

// Given CI configuration, when inspected, then both events run setup, regressions, and the gate in order.
describe("release CI workflow", () => {
  it("runs the gate on push and pull request with the same triggers and job name", () => {
    const workflow = readFileSync(join(here, "ci.yml"), "utf8");
    assert.match(workflow, /^name: gate$/m);
    assert.match(workflow, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\nconcurrency:\n/m);
    assert.match(workflow, /^permissions:\n  contents: read$/m);
    assert.match(workflow, /^  gate:\n    runs-on: ubuntu-24\.04$/m);
    const actions = workflow.split("\n").filter((line) => /uses:/.test(line));
    assert.equal(actions.length, 1);
    assert.match(actions[0], /^\s+- uses: actions\/checkout@[0-9a-f]{40} # v\d+\.\d+\.\d+$/);
  });
});

// Given the crates.io package step, when it runs with a stub cargo, then only the allowed list passes.
describe("crates.io package step", () => {
  const project = resolve(here, "..", "..");
  const listing = spawnSync("cargo", ["package", "--list", "--allow-dirty", "--offline"], {
    cwd: project,
    encoding: "utf8",
  });
  const realList = listing.stdout.split("\n").filter((line) => line);
  function packageStep(list, exitCode = 0) {
    const root = mkdtempSync(join(tmpdir(), "gate-package-"));
    roots.push(root);
    const bin = join(root, "bin");
    mkdirSync(bin);
    writeFileSync(join(root, "list.txt"), list.map((line) => `${line}\n`).join(""));
    writeFileSync(join(bin, "cargo"), `${SHEBANG}cat "${join(root, "list.txt")}"\nexit ${exitCode}\n`);
    chmodSync(join(bin, "cargo"), 0o755);
    for (const file of list.filter((path) => !path.includes("/"))) {
      writeFileSync(join(root, file), "stub\n");
    }
    const source = readFileSync(gateSource, "utf8");
    const step = source.match(/step "crates\.io package: file list and size"\n([\s\S]*?)(?=\nstep ")/);
    assert.ok(step, "the gate must check the crates.io package");
    return spawnSync("/bin/bash", ["-e", "-c", step[1]], {
      cwd: root,
      env: { ...process.env, PATH: `${bin}:${process.env.PATH}` },
      encoding: "utf8",
    });
  }
  it("the list of this repository passes", () => {
    assert.equal(listing.status, 0, listing.stderr);
    const r = packageStep(realList);
    assert.equal(r.status, 0, r.stdout + r.stderr);
    assert.match(r.stdout, new RegExp(`^crates\\.io package: ${realList.length} files, archive \\d+ bytes$`, "m"));
  });
  it("an extra path fails and the message names it", () => {
    const r = packageStep([...realList, "tools/gate.sh"]);
    assert.notEqual(r.status, 0);
    assert.match(r.stderr, /path not allowed in the package: tools\/gate\.sh/);
  });
  it("a list without LICENSE-MIT fails", () => {
    const r = packageStep(realList.filter((path) => path !== "LICENSE-MIT"));
    assert.notEqual(r.status, 0);
    assert.match(r.stderr, /required path missing from the package: LICENSE-MIT/);
  });
  it("a failing cargo fails", () => {
    const r = packageStep(realList, 1);
    assert.notEqual(r.status, 0);
    assert.match(r.stderr, /cargo package --list failed/);
  });
});

// Given the release workflow, when read, then it publishes only from a pushed v* tag with trusted publishing.
describe("release workflow", () => {
  const workflow = readFileSync(join(here, "release.yml"), "utf8");
  const PIN = /^\s+(- )?uses: [\w.-]+\/[\w.-]+@[0-9a-f]{40} # \S+$/;
  function job(text, name) {
    const m = text.match(new RegExp(`^ {2}${name}:\\n([\\s\\S]*?)(?=^ {2}\\S|(?![\\s\\S]))`, "m"));
    assert.ok(m, `missing job ${name}`);
    return m[1];
  }
  const checks = {
    trigger(t) {
      assert.match(t, /^name: release$/m);
      assert.match(t, /^on:\n  push:\n    tags: \["v\*"\]\n  workflow_dispatch:\n/m);
      assert.equal((t.match(/^on:/gm) || []).length, 1);
      assert.match(t, /^permissions:\n  contents: read$/m);
    },
    noSecrets(t) {
      assert.ok(!t.includes("secrets."), "the workflow must not use a stored secret");
    },
    tokenScope(t) {
      const publish = job(t, "publish-crate").split(/^ {6}- /m).filter((s) => /^run: cargo publish --locked$/m.test(s));
      assert.equal(publish.length, 1, "one cargo publish step is required");
      assert.match(publish[0], /^ {8}if: steps\.exists\.outputs\.found == 'false'$/m);
      assert.ok(publish[0].includes("CARGO_REGISTRY_TOKEN: ${{ steps.auth.outputs.token }}"));
      assert.equal((t.match(/CARGO_REGISTRY_TOKEN/g) || []).length, 1);
    },
    idToken(t) {
      assert.equal((t.match(/id-token: write/g) || []).length, 1);
      assert.match(job(t, "publish-crate"), /^ {6}id-token: write$/m);
      assert.ok(!job(t, "check").includes("id-token"));
    },
    publishJob(t) {
      const p = job(t, "publish-crate");
      assert.match(p, /^ {4}needs: check$/m);
      assert.match(p, /^ {4}if: startsWith\(github\.ref, 'refs\/tags\/v'\)$/m);
      assert.match(p, /^ {4}environment: crates-io$/m);
    },
    checkJob(t) {
      const c = job(t, "check");
      assert.match(c, /^ {4}runs-on: ubuntu-24\.04$/m);
      assert.ok(!c.includes("tools/gate.sh"), "the check job must not run the full gate");
      assert.ok(c.includes("cargo test --workspace --locked --release"));
    },
    pins(t) {
      const actions = t.split("\n").filter((line) => /uses:/.test(line));
      assert.ok(actions.length >= 4);
      for (const action of actions) assert.match(action, PIN);
    },
  };
  for (const [name, check] of Object.entries(checks)) {
    it(`release.yml passes the ${name} check`, () => check(workflow));
  }
  const mutations = [
    ["a stored secret token", "steps.auth.outputs.token", "secrets.CARGO_REGISTRY_TOKEN", ["noSecrets", "tokenScope"]],
    ["id-token in the check job", "    runs-on: ubuntu-24.04\n    steps:", "    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n    steps:", ["idToken"]],
    ["no environment", "    environment: crates-io\n", "", ["publishJob"]],
    ["the full gate in the check job", "      - run: cargo fetch --locked\n", "      - run: cargo fetch --locked\n      - run: nice -n 10 tools/gate.sh\n", ["checkJob"]],
    ["an action not pinned to a commit", "dtolnay/rust-toolchain@e97e2d8cc328f1b50210efc529dca0028893a2d9", "dtolnay/rust-toolchain@stable", ["pins"]],
    ["no manual start", "  workflow_dispatch:\n", "", ["trigger"]],
  ];
  for (const [label, from, to, failing] of mutations) {
    it(`a mutation with ${label} fails the check`, () => {
      const mutated = workflow.split(from).join(to);
      assert.notEqual(mutated, workflow, "the mutation must change the text");
      for (const name of failing) {
        assert.throws(() => checks[name](mutated), assert.AssertionError, name);
      }
    });
  }
});
