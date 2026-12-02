## Scope and ownership

Preserve the pinned comment and quoting rules in UML source and included UML text. Retain the authored fragments even when visible command text is discontinuous.

Ready. Own the comment scanner in document.rs. Coordinate block framing with Files/JSON.

## Compatibility evidence

Derive the construct inventory from the pinned implementation, guide and existing matrix before coding. Record a disposition for every inventory entry by applicable family or host. Compare unchanged inputs against pinned Java and independent assertions through the public API. A passing representative example establishes its own scope. Keep unimplemented in-scope entries open; distinguish Java rejections and the agreed TIM and resource permission boundaries.

## Pinned inventory

The oracle is the GPL Java 1.2026.2 JAR (bb8550d) with the
[baseline SHA-256](../../../tests/plantuml-baseline/README.md).
The [PlantUML comment guide](https://plantuml.com/commons#comments) documents
whole-line apostrophes and ordinary block comments. The pinned
[comment line classifier](https://github.com/plantuml/plantuml/blob/bb8550d/src/main/java/net/sourceforge/plantuml/text/TLineType.java),
[inner-comment pass](https://github.com/plantuml/plantuml/blob/bb8550d/src/main/java/net/sourceforge/plantuml/text/StringLocated.java),
and [continuation filter](https://github.com/plantuml/plantuml/blob/bb8550d/src/main/java/net/sourceforge/plantuml/preproc2/ReadFilterMergeLines.java)
establish the precedence and the extra splice syntax. The probes compared
`-syntax`, `-preproc` and visible SVG text under OpenJDK 17.0.15.

| Construct | Pinned observation and disposition |
|---|---|
| First non-space apostrophe | Discards the line. An apostrophe within sequence message text survives. Shared by UML family parsers and included commands. The line classifier recognizes a nonbreaking space, while ordinary edge stripping uses Java trim rules. |
| Ordinary same-line `/' … '/` | A leading pair leaves the suffix. A trailing pair removes the rightmost opener and its suffix. A line that starts and ends with the ordinary markers is discarded, even when it contains command-like text. A pair between declaration tokens stays in the command and Java rejects the tested declaration. Multiple edge pairs follow this same precedence, including the overlapping opener and close in `/'/`. |
| Ordinary multiline | A line starting with an unmatched opener continues the comment through a line that ends in `'/`. An opener after command text stays in that command. An opener inside a comment starts no nested level. A close with a following command on the same line leaves the comment open. |
| Quoted delimiters | Ordinary delimiters inside the tested double-quoted component and TIM values survive. The special splice also runs inside quotes, including a single-quoted TIM value. |
| Special inline splice | `/'''` + zero or more ASCII letters, digits, underscores or hyphens + `'''/` is removed without inserting whitespace. Tested across declaration keywords, aliases, arrow tokens, and quoted label text. Spaces and non-ASCII letters in the tag are negative controls. Non-ASCII text in the surviving command retains its UTF-8 bytes. |
| Comment lines in a continuation | Java skips line and block comments while looking for the next physical line of a single-backslash continuation. The continuation filter runs before the surrounding comment pass, including inside a multiline comment. The combined command retains downstream bytes. |
| Frame recovery | Java can frame physical markers before the body comment pass. An unterminated body comment can make the first framed result empty or erroneous while a subsequent block still succeeds. Diagrs preserves its opaque preamble and attaches a located diagnostic to a frame interrupted by an open comment. A dangling continuation stops at a frame boundary. Top-level openings require an authored keyword. The tested closing tags reconstructed by a splice or continuation, and a closing tag after an ordinary leading comment, close the frame and leave the next sibling queryable. |
| Included source and TIM | Local included UML receives a fresh scan. Selection recognizes opening keywords formed by joining continuation tails before the outer comment pass. A splice processed by the outer pass cannot create an included frame. Commented directives never reach the resolver. A spliced directive keeps the ordinary permission checks and include origin. TIM execution remains bounded by the independent default-off grants. |
| Other hosts | Java preprocesses standalone Creole, including dropping whole-line apostrophe comments and removing special inline splices. Diagrs keeps the raw body for the Creole parser. Files and JSON retain comment-like text and backslashes as authored data. The structured-data adapter owns any YAML rules. Java's source-code wrappers (`UncommentReadLine`) and Jaws triple-line delimiters are separate input framing extensions outside this inventory. |

Before the change, diagrs truncated a command at the first unquoted opener,
treated a close with trailing text as ending a multiline comment, and had no
byte mapping past an inline gap. The shared scanner now supplies the trimmed
visible command, its authored envelope, and its contributing byte ranges.
Expansion keeps one origin entry per command. `ExpandedBlock::authored_fragments`
projects an expanded range onto disjoint source spans, including ranges in
included files and replayed subparts. A transformed TIM command falls back to
its authored envelope when there is no byte-for-byte mapping. Narrow structural
origins, rich-text diagnostics and shared references use the same projection.
Portable inspection v1 and v2 retain their existing single-range origins and
diagnostic schemas. Use the Rust API for the contributing fragments. A
regression test exercises portable recovery across named UML, Files and JSON
frames in a single document.

The frame recovery and continuation boundary choices in the inventory apply
to diagrs' document framing. The comment scanner preserves the single-range
diagnostic and partial model for an interrupted frame, even when Java
produces an empty result or error image. Java's command-line error reporting
and output framing belong to the PlantUML CLI compatibility change. The
bounded preprocessing change owns additional TIM execution forms, and the
Creole change owns standalone text rendering and markup. With a continued or
spliced closing marker followed immediately by a named sibling, Java can emit
only the first result. With an open comment and a splice inside the closing
marker, Java can instead report one empty result for the entire input.
Diagrs recovers the following explicit opening and diagnoses an interrupted
block locally.

`tests/pipeline-consumer/fixtures/comments` contains the unchanged Java and
diagrs inputs for the paired examples. With the verified JAR, use
`java -jar "$jar" -charset UTF-8 -syntax < "$input"` on each `.puml` file.
`split.puml` gives DESCRIPTION (two entities), ERROR on diagram line 1, and
DESCRIPTION (one entity), with exit 200. `boundaries.puml` gives DESCRIPTION
(three entities) and SEQUENCE (two participants), with exit 0. For the include
probe, run from the fixture directory with an input containing
`!inc/'''gap'''/lude included.iuml` and `component Main` in a UML frame. Java
accepts with two entities, and the public consumer test checks permission and
origin behavior independently.
