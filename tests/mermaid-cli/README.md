# Mermaid CLI process acceptance

The oracle is the published npm package
[`@mermaid-js/mermaid-cli@11.12.0`](https://github.com/mermaid-js/mermaid-cli/releases/tag/11.12.0).
The release updated its Mermaid dependency to 11.12.0. The comparison installs
that exact Mermaid version and Puppeteer 23.11.1 alongside the CLI. The npm
tarball's integrity is
`sha512-a0swOS6PByXKi0dZnLQQIhbtUEu7ubc6bojmIqXqvUPq7mIJukCNEvVBTv6IAbuEWqB3Ti8QntupoGdz3ej+kg==`.

Run from the repository root with Node.js, npm, Cargo and Python 3. Set
`PUPPETEER_EXECUTABLE_PATH` to an existing compatible Chrome or Chrome headless
shell executable. The recorded run used Chrome for Testing headless shell
133.0.6943.53 with Node.js 24.20.0 and npm 11.19.0 on macOS arm64.

```sh
work=$(mktemp -d)
mkdir -p "$work/oracle"
(
  cd "$work/oracle"
  npm init --yes
  PUPPETEER_SKIP_DOWNLOAD=true npm install --ignore-scripts --save-exact \
    @mermaid-js/mermaid-cli@11.12.0 mermaid@11.12.0 puppeteer@23.11.1
)
export CARGO_TARGET_DIR="$work/target" CARGO_INCREMENTAL=0
export CARGO_PROFILE_RELEASE_OPT_LEVEL=1 CARGO_PROFILE_RELEASE_STRIP=debuginfo
cargo install --locked --path crates/apps/mermaid-cli --root "$work/install"
cargo install --locked --path crates/apps/diagrs-cli --root "$work/install"
cargo install --locked --path crates/apps/plantuml-cli --root "$work/install"
python3 tests/mermaid-cli/verify.py --oracle "$work/oracle" --install "$work/install"
```

The Python caller uses fresh directories outside the checkout for each
implementation and prepends the chosen installation to PATH. It invokes
`mmdc -i … -o …` with the same arguments and unchanged files in both
directories. It verifies both streams, exit status, artifact names and SVG
labels in XML. On Unix it compares new and existing output permissions
under a fixed umask. It also checks PNG and `opt` as measured differences
and runs all three Cargo-installed commands from their shared prefix.

See the [CLI support matrix](../../docs/compatibility/mermaid-cli.md) for the
observed results.
