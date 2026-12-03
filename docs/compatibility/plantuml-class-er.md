# PlantUML Class and Information Engineering input

The reference is the checksum-pinned Java PlantUML **1.2026.2** JAR, build
`bb8550d`. The finite inventory below uses original inputs. The paired
example includes conventional Java, Java ELK where an alternate renders, and
diagrs SVG. The first two blocks also include diagrs PNG.
[Oracle harness](../../tests/plantuml-baseline/README.md) ·
[Paired Class, ER and Sequence examples](examples/class-er.md)

| Input | Typed and portable facts | SVG and PNG presentation |
|---|---|---|
| Class body attributes and operations | An attribute, parameter or result retains array suffixes and balanced nested generic arguments. Attributes and parameters support `name : Type` and `Type name`. Results support `name() : Type` and `Type name()`. Parameters retain their own UTF-8 byte ranges. Existing visibility stays independent of static and abstract member flags. | The measured text column keeps the complete signature. Static members are underlined and abstract operations are italicized. Public, private, protected and package visibility use a circle, square, diamond and triangle, respectively. Property icons are hollow and method icons are filled. Unmarked rows share the text column. `skinparam classAttributeIconSize 0` renders the markers as text. |
| Default spots and `hide/show … circle` | Class, abstract Class, Interface, Enum and Entity retain distinct typed kinds. The default glyph and its visibility are view properties. | The respective spots are green C, cyan A, violet I, coral E and green E. The tested global, name, alias, stereotype and Class kind selectors can suppress or restore a spot. An authored stereotype is a separate header row centered above the name by default. |
| Colored spot stereotype `<<(Q,#58BFA2) dispatch>>` | The typed Class model and portable v2 payload expose the spot letter and RGB color separately from the stereotype roles. Declaration styling resolves against the role text. | The letter is painted inside the colored spot by the classifier name. The stereotype label displays separately. |
| `*--`, `--*`, `o--`; quoted endpoint multiplicities | A composition or aggregation points from the whole to the part. `from_end` and `to_end` retain the quoted text at the same classifier after reversal. Directed associations retain multiplicities when the arrow reverses as well. A quoted endpoint name remains a name. The decorated and multiplicity forms can introduce implicit classifiers in the authored package and visual group. | The whole gets a filled composition diamond or a hollow aggregation diamond. ELK places measured text beside the corresponding endpoint and independently places the central relation label. |
| `entity` declarations with bodies | The Class model exposes the `entity` classifier kind, ordered attributes and `--` separator rows. A leading `*` marks a mandatory field. Roles such as `<<PK>>` and `<<FK>>` remain authored stereotypes. Types such as `decimal(10,2)` retain their spelling. | Fields and dividers follow authored order. Mandatory fields have a dot and stereotype roles appear with the field. |
| Information Engineering connectors | Source-side `\|\|`, `\|o`, `}o`, `}\|`, `}` and target-side `\|\|`, `o\|`, `o{`, `\|{`, `{` encode exactly one, zero or one, zero or many, one or many and many. Solid `--` and dotted `..` use the shared connector style. | Bar, circle and fork geometry follows the corresponding endpoint. Authored dotted strokes retain solid endpoint markers. |
| Entity dispatch | An entity body or crow’s-foot connection supplies Class family evidence. The bodyless crow’s-foot probe resolves both aliases. A bodyless `entity` followed by a Sequence message stays a Sequence participant, including a target-circle message and a block where both participants are declared as entities. | Structural entities render in the Class pipeline. Sequence entities retain their participant heads and messages in the Sequence pipeline. |

The reference audit points to the local PlantUML_RUST Class and ER parsers,
their grammars, and the Class member, spot, multiplicity, relation and ER
corpus cases. Their recorded SVG versions differ from the pinned Java
reference. Reviewed repo examples use independently authored fixtures. The
consumer checks compare typed queries, the v2 syntax and semantic payloads,
author locations and source-linked scene paint.
[Reference audit](../reference-audit.md) ·
[Analysis checks](../../tests/pipeline-consumer/tests/plantuml_structural_uml.rs) ·
[Scene checks](../../tests/pipeline-consumer/tests/uml_render.rs)

The `complete-plantuml-classifier-and-fragment-presentation` change
compares these roles against the pinned Java renderer. Tests check the glyph
colors, member icon fills, alignment and zero-size text mode through the
public Class pipeline. They also cover hidden methods, note anchors and
source-linked inspection. Java and diagrs use different fonts and card
geometry. Other classifier dialects and icon styles are outside this comparison.
[Classifier scene checks](../../tests/pipeline-consumer/tests/uml_render.rs) ·
[Method visibility checks](../../tests/pipeline-consumer/tests/plantuml_visibility.rs) ·
[Member note checks](../../tests/pipeline-consumer/tests/plantuml_annotations.rs)

Quoted labels denote authored multiplicity text and may contain words such as
`many`. Crow’s-foot markers carry semantic cardinality. The structural input
follow-up covers authored Class sections, text rows, scoped lookup and
supported inline inheritance clauses. It preserves the quoted defaults in the
Class details fixture as text alongside its typed operations. The linked Class
details previews show the earlier recovery behavior. Class declaration
generics, typed parameter defaults and compound endpoint decorations remain
open. [Structural input follow-up](plantuml-structural-input.md)
