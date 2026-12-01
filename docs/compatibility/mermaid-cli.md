# Mermaid command-line compatibility

The [`diagrs mmdc` mode](../../crates/apps/mermaid-cli/README.md) implements
the command. Release archives include a sibling `mmdc` launcher. The verified workflow uses `mmdc -i input.mmd -o output.svg`
from a clean consumer directory. `--input` and `--output` are equivalent
shim options. Input and output paths resolve from the working directory.
The supported syntax follows the [Mermaid sequence matrix](mermaid.md).

The comparison targets upstream Mermaid CLI **11.12.0** with Mermaid
**11.12.0**. Its [black-box acceptance suite](../../tests/mermaid-cli/README.md)
selects each executable on PATH and checks the requested artifact,
exit status and both streams. `diagrs`, `plantuml` and `mmdc` were
tested from the same command directory.

| Case | Upstream | Shim |
|---|---|---|
| [Implicit participants and one message](../../tests/mermaid-consumer/fixtures/message.mmd) | Exit 0, progress on stdout, empty stderr, SVG at the requested path with Client, Billing and pay. | Same process and content checks pass. |
| [Aliases, dashed reply and alternative branches](../../tests/mermaid-consumer/fixtures/alternatives.mmd) | Exit 0, progress on stdout, empty stderr, SVG at a path containing spaces. | Same process checks pass. Both SVGs include the participant names, three message labels and both branch labels. |
| [Malformed message](../../tests/mermaid-cli/fixtures/invalid.mmd) | Exit 1, progress on stdout, parser error on stderr, no new output. | Exit 1, same progress, source path and line on stderr, no new output. Both preserve an existing destination when analysis fails. |
| Unknown extension `.txt` | Exit 1, empty stdout, extension error on stderr, no output. | Exit 1, empty stdout, SVG-only extension error on stderr, no output. |
| PNG output for the valid message | Exit 0, progress on stdout, empty stderr, PNG at the requested path. | Exit 1, empty stdout, SVG-only extension error on stderr, no output. |
| [Sequence with an `opt` group](../../tests/mermaid-consumer/fixtures/unsupported.mmd) | Exit 0, progress on stdout, empty stderr, SVG includes the optional group. | Exit 1, progress on stdout, unsupported statement on stderr, no output. |

The progress line in these cases is `Generating single mermaid chart`. The
shim uses its own diagnostics, font, layout and SVG glyph outlines. Pixel,
geometry and diagnostic wording parity are outside the verified workflow.
The shim requires both named paths and an existing output directory. It
writes through a temporary file in that directory and replaces the destination
entry on success. On Unix both CLIs apply the caller's umask to new SVGs and
preserve the permission bits of existing regular SVGs.

Upstream workflows outside the shim's scope include standard input and output,
default output naming, Markdown processing, PNG and PDF, output format
overrides, themes, CSS, browser configuration and other rendering flags.
Help and version report the Rust shim's interface and package identity.
Other Mermaid diagram types and sequence constructs outside the syntax matrix
remain outside the rendering scope.
