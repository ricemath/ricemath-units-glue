// Regression tests of the prerequisite block and the workflow pin step of tools/gate.sh.
// Each case runs a copy of the gate with a PATH that holds only stub tools.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { chmodSync, copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { after, describe, it } from "node:test";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const gateSource = resolve(here, "..", "..", "tools", "gate.sh");

const TOOLS = [
  "c++", "cargo", "cc", "clang-tidy", "cobc", "cppcheck", "g++", "gcc", "go", "gofumpt", "goimports",
  "golangci-lint", "mh_lint", "mh_metric", "mh_style", "mkoctfile", "nm", "node", "octave",
  "perl", "perlcritic", "perltidy", "podchecker", "prove", "python3", "ruff", "rustup",
  "staticcheck", "tsc", "wine", "x86_64-w64-mingw32-gcc",
];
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
function runGate({ missing = null, targets = TARGETS, rustupFails = false, workflows = {} } = {}) {
  const root = mkdtempSync(join(tmpdir(), "gate-prereq-"));
  roots.push(root);
  const bin = join(root, "bin");
  const home = join(root, "home");
  const repo = join(root, "repo");
  for (const d of [bin, home, join(repo, "tools"), join(repo, ".github", "workflows")]) {
    mkdirSync(d, { recursive: true });
  }
  copyFileSync(gateSource, join(repo, "tools", "gate.sh"));
  for (const tool of TOOLS) {
    if (tool === missing) continue;
    const path = join(bin, tool);
    writeFileSync(path, SHEBANG + stubBody(tool, targets, rustupFails));
    chmodSync(path, 0o755);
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

// Given each tool that the gate requires, when the setup is read, then the setup or the runner image provides it.
const PROVIDERS = {
  "c++": "build-essential", "cc": "build-essential", "g++": "build-essential", "gcc": "build-essential",
  "nm": "binutils", "clang-tidy": "clang-tidy", "cobc": "gnucobol", "cppcheck": "cppcheck", "cargo": "RUNNER:ci.yml:rustup toolchain install",
  "rustup": "RUNNER:ci.yml:rustup toolchain install", "go": "RUNNER:ci.yml:setup-go", "node": "RUNNER:ci.yml:setup-node",
  "gofumpt": "mvdan.cc/gofumpt@", "goimports": "x/tools/cmd/goimports@", "golangci-lint": "golangci-lint/v2/cmd/golangci-lint@",
  "staticcheck": "cmd/staticcheck@", "mh_lint": "miss_hit==", "mh_metric": "miss_hit==", "mh_style": "miss_hit==",
  "mkoctfile": "octave-dev", "octave": " octave ", "perl": "RUNNER", "perlcritic": "libperl-critic-perl",
  "perltidy": "Perl::Tidy@", "podchecker": "RUNNER", "prove": "RUNNER", "python3": "RUNNER", "ruff": "ruff==",
  "tsc": "typescript@", "wine": " wine ", "x86_64-w64-mingw32-gcc": "gcc-mingw-w64-x86-64",
};
describe("setup provides every gate tool", () => {
  const setup = readFileSync(join(here, "gate-setup.sh"), "utf8") + " ";
  const ci = readFileSync(join(here, "ci.yml"), "utf8");
  for (const tool of TOOLS) {
    it(`${tool} is provided`, () => {
      const key = PROVIDERS[tool];
      assert.ok(key, `no provider listed for tool ${tool}`);
      if (key === "RUNNER") return;
      if (key.startsWith("RUNNER:")) {
        assert.ok(ci.includes(key.split(":")[2]), `tool ${tool} is not installed by ci.yml`);
        return;
      }
      assert.ok(setup.includes(key), `tool ${tool} is not installed by gate-setup.sh`);
    });
  }
  it("Perl::Tidy has a fixed version and apt perltidy is not used", () => {
    assert.match(setup, /Perl::Tidy@\d{8}/);
    assert.ok(!/\bperltidy\b/.test(setup.split("\n").filter((l) => l.includes("apt-get")).join("\n")));
  });
  it("pytest and Test2::V0 are installed", () => {
    assert.ok(setup.includes("pytest=="));
    assert.ok(setup.includes("libtest2-suite-perl"));
  });
});

describe("missing tool", () => {
  for (const tool of TOOLS) {
    it(`${tool} missing`, () => {
      assertRefused(runGate({ missing: tool }), `required tool ${tool} is not installed`);
    });
  }
});

describe("missing Rust target", () => {
  for (const target of TARGETS) {
    it(`${target} missing`, () => {
      const others = TARGETS.filter((t) => t !== target);
      assertRefused(
        runGate({ targets: others }),
        `required Rust target ${target} is not installed (rustup target add ${target})`,
      );
    });
  }
  it("rustup fails", () => {
    assertRefused(runGate({ rustupFails: true }), "cannot list installed Rust targets");
  });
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
    // The stub cargo stops the gate after the step, at the first cargo command.
    assert.equal(r.status, 73, r.out);
  });
  it("a folder without a workflow passes the step", () => {
    const r = runGate();
    assert.ok(!r.out.includes("not pinned"), r.out);
    assert.equal(r.status, 73, r.out);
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
  it("installs the Excel lint dependencies in the gate's JavaScript tools folder", () => {
    const setup = readFileSync(join(here, "gate-setup.sh"), "utf8");
    assert.match(setup, /RICEMATH_JS_TOOLS:-\$HOME\/\.local\/share\/ricemath-js-tools/);
    assert.match(setup, /npm install --prefix "\$JS_TOOLS"/);
    for (const dependency of ["typescript", "eslint", "typescript-eslint", "prettier", "@types/node"]) {
      assert.ok(setup.includes(`${dependency}@`), `missing runner dependency: ${dependency}`);
    }
  });
  it("runs the gate on push and pull request with pinned actions", () => {
    const workflow = readFileSync(join(here, "ci.yml"), "utf8");
    assert.match(workflow, /^name: gate$/m);
    assert.match(workflow, /^on: \[push, pull_request\]$/m);
    assert.match(workflow, /^permissions:\n  contents: read$/m);
    assert.match(workflow, /^  gate:\n    runs-on: ubuntu-24\.04$/m);
    const actions = workflow.split("\n").filter((line) => /uses:/.test(line));
    assert.equal(actions.length, 3);
    for (const action of actions) {
      assert.match(action, /^\s+- uses: actions\/[\w-]+@[0-9a-f]{40} # v\d+\.\d+\.\d+$/);
    }
    let previous = -1;
    for (const step of [
      "rustup toolchain install 1.100.1 --profile minimal --component clippy,rustfmt",
      "rustup default 1.100.1",
      "bash .github/workflows/gate-setup.sh",
      "node --test .github/workflows/gate-prerequisites.mjs",
      "nice -n 10 tools/gate.sh",
    ]) {
      const index = workflow.indexOf(step);
      assert.ok(index > previous, `missing or out-of-order step: ${step}`);
      previous = index;
    }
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

// Given the release workflow, when read, then it publishes only from a checked tag with a step-scoped organisation token.
describe("release workflow", () => {
  const workflow = readFileSync(join(here, "release.yml"), "utf8");
  it("runs only on a pushed v* tag", () => {
    assert.match(workflow, /^name: release$/m);
    assert.match(workflow, /^on:\n  push:\n    tags: \["v\*"\]\n(?! )/m);
    assert.equal((workflow.match(/^on:/gm) || []).length, 1);
    assert.ok(!/pull_request|workflow_dispatch|schedule|branches:/.test(workflow));
  });
  it("uses read permissions and publish-crate needs check and uses crates-io", () => {
    assert.match(workflow, /^permissions:\n  contents: read$/m);
    const job = workflow.split(/^ {2}publish-crate:$/m)[1];
    assert.ok(job, "missing job publish-crate");
    assert.match(job, /^ {4}permissions:\n {6}contents: read$/m);
    assert.match(job, /^ {4}needs: check$/m);
    assert.match(job, /^ {4}environment: crates-io$/m);
    assert.match(workflow, /^ {2}check:\n {4}runs-on: ubuntu-24\.04$/m);
    assert.match(workflow, /cargo publish --dry-run --locked/);
    assert.ok(workflow.includes('test "${GITHUB_REF_NAME}" = "v${v}"'));
  });
  it("pins each action by a full commit hash with its tag", () => {
    const actions = workflow.split("\n").filter((line) => /uses:/.test(line));
    assert.ok(actions.length >= 4);
    for (const action of actions) {
      assert.match(action, /^\s+(- )?uses: [\w.-]+\/[\w.-]+@[0-9a-f]{40} # v\d+\.\d+\.\d+$/);
    }
  });
  function checkPublishToken(text) {
    assert.ok(!/id-token|crates-io-auth-action/.test(text));
    assert.equal((text.match(/secrets\./g) || []).length, 1);
    const job = text.match(/^ {2}publish-crate:\n([\s\S]*?)(?=^ {2}\S|(?![\s\S]))/m);
    assert.ok(job, "missing job publish-crate");
    const steps = job[1].split(/^ {6}- /m).slice(1);
    const publish = steps.filter((step) => /^ {8}run: cargo publish --locked$/m.test(step));
    assert.equal(publish.length, 1, "one cargo publish step is required");
    assert.match(publish[0], /^if: steps\.exists\.outputs\.found == 'false'$/m);
    assert.equal(
      publish[0].split("\n        env:\n")[1]?.trimEnd(),
      "          CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}",
    );
  }
  it("keeps the version-exists step before the conditional publish step", () => {
    assert.match(workflow, /id: exists\n[\s\S]*https:\/\/index\.crates\.io\/ri\/ce\/ricemath-units-glue/);
    assert.match(workflow, /echo "found=true" >> "\$GITHUB_OUTPUT"/);
    assert.match(workflow, /echo "found=false" >> "\$GITHUB_OUTPUT"/);
    assert.ok(workflow.indexOf("id: exists") < workflow.indexOf("run: cargo publish --locked"));
  });
  it("allows only the organisation secret in the conditional publish step env", () => {
    checkPublishToken(workflow);
  });
  // Given a misplaced token, when checked, then both job scope and a second step are rejected.
  for (const location of ["job", "second step"]) {
    it(`rejects the token at ${location} scope`, () => {
      const tokenEnv = "        env:\n          CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n";
      assert.ok(workflow.includes(tokenEnv), "the real workflow must provide the publish token");
      const misplaced = location === "job"
        ? workflow.replace(tokenEnv, "").replace("  publish-crate:\n", "  publish-crate:\n    env:\n      CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n")
        : workflow + "      - run: echo test\n" + tokenEnv;
      assert.throws(() => checkPublishToken(misplaced), assert.AssertionError);
    });
  }
});
