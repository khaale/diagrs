# Component style precedence

[PlantUML support matrix](../plantuml.md) · [Example index](README.md)

Two matching component selectors set the background. The later fill wins, and the earlier font size remains in effect. The preview also exercises nested packages, ports, and Cyrillic labels.

## Input

Uses default input permissions (all grants off).

[`input.puml`](../../../tests/pipeline-consumer/fixtures/m3/compound.puml)

```plantuml
@startuml
<style>
componentDiagram {
  component {
    BackgroundColor #ddeeff
    FontSize 19
  }
  component {
    BackgroundColor #ddffdd
  }
}
</style>
package Left {
  package InnerLeft {
    component "Обработка платёжных\nпоручений" as A {
      portout send
    }
  }
}
package Right {
  package InnerRight {
    component "Шлюз" as B {
      portin receive
    }
  }
}
send --> receive : отправка
@enduml
```

## Diagrs output

**Block 1 · Preview** (`elk` layout)

![Component style precedence, block 1](component-styles-block-1.svg)

<details>
<summary>Verified analysis observations</summary>

## Observed diagrs analysis

- Block 1 is **Complete** with `diagrs.structural` and 0 diagnostic(s).

Source locations use zero-based UTF-8 byte ranges with an exclusive end.

### Block count

```json
1
```

### Block 1 status

```json
{
  "completeness": "Complete",
  "diagnostics": []
}
```

### Winning style values and their authored spans

```json
{
  "fill": {
    "value": [
      221,
      255,
      221
    ],
    "source_span": {
      "file": "input.puml",
      "start_byte": 117,
      "end_byte": 140
    }
  },
  "font_size": {
    "value": 19.0,
    "source_span": {
      "file": "input.puml",
      "start_byte": 83,
      "end_byte": 94
    }
  }
}
```

</details>
