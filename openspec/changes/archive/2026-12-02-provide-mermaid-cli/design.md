## Compatibility boundary

First select and pin a Mermaid CLI release whose Mermaid dependency covers the frontend fixture. Record its invocation and behavior on a supported sequence, an invalid file and an unavailable format. Start with `mmdc -i input.mmd -o output.svg`. The crate uses the public facade with the Mermaid frontend and sequence pipeline. It owns its upstream arguments, stream and status conventions. Track partial CLI compatibility separately from Mermaid syntax coverage. [Mermaid CLI usage](https://github.com/mermaid-js/mermaid-cli#usage)
