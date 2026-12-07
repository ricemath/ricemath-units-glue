# demand-784c3f6e worker notes

Plan: make wasm/js the npm package @ricemath/units-glue (package.json files/version/publishConfig/repository/engines),
load() with no argument reads the packaged units-glue.wasm, wasm/build-npm.sh, wasm/js/README.md,
.github/workflows/npm.yml (OIDC trusted publishing), test wasm/tests/package.mjs (npm pack, extract, import, load()).
Scope note: .gitignore and units-glue.d.ts are not in the scope list, but the task text asks for both; minimal edits.

- A Bash heredoc edit was denied; switched to the Edit/Write tools. Done: js, d.ts, package.json, build-npm.sh, .gitignore.
