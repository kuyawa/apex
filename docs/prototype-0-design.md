# Prototype 0 — Design Notes for AppLayout and AppFormat

**Status:** Retrospective design record for prototype 0; not a standard and not a formal language study  
**Recorded:** 2026-12-26  
**Related:** [Prototype 0 specification](prototype-0.md) · [AppLayout](AppLayout.md) · [AppFormat](AppFormat.md) · [AppView](AppView.md) · [ARCHITECTURE.md](../ARCHITECTURE.md)

## Purpose

This document records why prototype 0's AppLayout (APL) and AppFormat (APF) syntax looks the way it does: the constraints, the prior art that influenced it, the alternatives that were not chosen, and what is deliberately provisional. It is a reference for future design work and study, not a normative specification.

The syntax was invented during the implementation of the Hello vertical slice on 2026-12-26. It was not derived from a formal user study or a benchmark of existing formats. The decision process was a rapid prototype pass guided by the decisions already recorded in the architecture and piece documents.

## The design brief

The following constraints were already in place before the grammar existed:

| Aim | Consequence for the syntax |
|---|---|
| Apps are the primitive, not documents | No HTML-like tags, page-based vocabulary, or document nodes. |
| AppView owns control behavior | Layout chooses semantic controls; it does not describe how a Button or Label behaves. |
| Structure and appearance are separate | APL defines nodes; APF defines named appearance properties. |
| APL should be inspectable and validatable | Declarative data, a small strict grammar, rejection of unknown nodes and properties. |
| The window and scene are distinct | Window title and size live in the manifest; APL describes the scene inside the window. |
| Strip document styling defaults | No CSS-style selectors, specificity, cascade, or inheritance. |
| A first working proof was needed | A tiny grammar that could be lexed, parsed, tested, and rendered quickly. |
| Human and AI authorability | Literal text, readable blocks, explicit names, and predictable structure rather than terse symbolic syntax. |

The aim was not to settle the final APL or APF. It was to make the first honest end-to-end path: a manifest, a layout, a format, an APX package, and a window showing a centered label.

## Prior art and points of departure

No existing format was used as a formal template or copied. These were the conceptual reference points:

- **SwiftUI, Flutter, and Jetpack Compose** — the general idea of a declarative tree of semantic views, with containers that arrange children. The clearest specific analogue to prototype 0's `center { label ... }` is Flutter's `Center(child: Text(...))`.
- **CSS and design tokens** — the idea of named appearance definitions with background, color, and size, plus familiar hex colors. APF takes the theme-table side of this idea and deliberately leaves out the stylesheet machinery.
- **Native UI frameworks** — the vocabulary of controls: Label, Button, TextField, List, Toolbar, Menu. These are behaviors, not document elements.
- **HTML and JSX** — a negative reference: what not to carry over. No angle brackets, no closing tags, no DOM, no document-scoped events.
- **General block languages and configuration formats** — braces, quoted strings, and named blocks are a common design vocabulary. They were used for familiarity, not because one specific notation was a guide.

SwiftUI was an influence in spirit, not a syntax to clone. SwiftUI is code: view values, modifiers, state, type inference, and result builders. APL is serializable data. The final form may become more SwiftUI-like or more explicitly designed for AI authoring, but prototype 0 makes no commitment either way.

## AppLayout decisions

The prototype layout:

```apl
# AppLayout prototype 0 for the Hello app.
scene {
    format "page"

    center {
        label "Hello, World!" {
            format "title"
        }
    }
}
```

### 1. A rooted tree of semantic nodes

`scene` is the single root; `center` and `label` are children. There is no generic `box`, `div`, or free-form document structure. The node names describe app semantics, so the runtime can attach behavior, focus, accessibility, and future contracts to them.

This borrows the tree shape from declarative UI frameworks but not the idea of generic document elements.

### 2. `scene`, not `page` or `window`

The window is a host concept with a title and dimensions; the scene is what the app displays inside it. Calling the root `scene` keeps the app-native vocabulary and avoids page/document echoes. It also leaves room for multiple scenes later without renaming the root concept.

### 3. Braces and whitespace, not tags or significant indentation

Braces make block boundaries explicit and cheap to lex. Angle brackets would bring markup baggage; YAML-style significant indentation makes whitespace structural and is easier to break through copy/paste or generated text. Line breaks and indentation in APL are for humans; the grammar ignores them.

### 4. A small node form

A node is a node type, an optional quoted text literal, and an optional block. `label "Hello, World!" { ... }` reads naturally and avoids a generic property soup for the only leaf text we needed. The parser rejects text where a node does not accept it.

### 5. Explicit `format` references, not inline styling

`format "title"` looks up a named definition in APF. This keeps structure and appearance in separate files, makes themes replaceable, and gives tools a name to validate. It is closer to CSS class names or design-token roles than to SwiftUI's inline view modifiers. The property name follows the AppFormat piece; "style" may be a future vocabulary choice.

There is no fallback cascade: if the format is undefined, startup fails. That makes the dependency visible instead of silently inheriting a document-style default.

### 6. `center` as an explicit layout container

Centering is expressed as a node with one child, so the scene grammar itself encodes the layout operation. Prototype 0 permits exactly one child. This avoids a generic alignment property and makes the rendering rule unambiguous: the child is centered in the available content area.

This is expected to grow into a family of layout containers — stack, row, split, pane, and so on — but the prototype only needs one.

### 7. No logic in the layout

There are no conditions, loops, expressions, or event handlers in APL. Those belong to AppScript. Keeping APL non-Turing-complete for now means it can be parsed, validated, inspected, and streamed without executing it. The grammar will likely need bindings and expressions later; how those are expressed is intentionally left open.

## AppFormat decisions

The prototype format:

```apf
format "page" {
    background "#0b1220"
}

format "title" {
    color "#f8fafc"
    size 44
}
```

### 1. A format is a named bundle of appearance properties

The APF file is a table of named formats. APL selects one with `format "name"`. There are no selectors or relationship rules: a name is simply looked up.

This is design-token/theming behaviour, not a style sheet. A format can be reused by any node that accepts it, and undefined references fail during loading.

### 2. The prototype property set is minimal

`background`, `color`, and `size` were all the Hello app needed. They cover a scene background and a label's foreground and type size. Keeping the set small also keeps the parser strict: unknown properties are errors, not silently ignored.

### 3. Familiar value notation

Colors use `#rrggbb` hex strings, which most designers and models already recognize. `size` is a plain integer in logical pixels. Quoted strings for colors and labels make token boundaries unambiguous; numeric values stay bare so they can be validated as numbers.

### 4. No cascade, no selectors, no inheritance

This is the most important break from CSS. There are no type or descendant selectors, specificity conflicts, or inherited document properties. A node uses the format it names; unspecified properties use documented defaults. That keeps rendering predictable and avoids recreating the document styling machinery the architecture explicitly rejected.

### 5. Theme metadata now, tokens and states later

Even this tiny format file already uses named roles (`page`, `title`). That is the seed of themes and design tokens. State variants (focused, selected, disabled), typography, animation, and role defaults are future AppFormat work, not claims made by prototype 0.

## Why the manifest is separate JSON

The manifest is machine metadata — identity, version, window, entry paths, permissions — not a human-facing layout surface. JSON is familiar, strictly parseable by existing tools, and easy to map into typed Rust structures. The authoring formats (APL and APF) are custom text because they need to be pleasant to read and write; the manifest does not need a new syntax.

Keeping the manifest in JSON also avoids forcing window and package metadata into the scene tree. Window title and dimensions belong to the app package/host; the scene belongs to AppView.

## Alternatives not chosen

| Alternative | Why it was not used for prototype 0 |
|---|---|
| HTML-like tags or JSX | Reintroduce document semantics, closing-tag noise, and host-language coupling. |
| Full JSON layout | Verbose for nested UI; quotes and commas obscure the tree. Fine for the manifest, less so for authoring APL. |
| YAML layout | Indentation is semantically fragile under copy/paste and generation; implicit types add parsing surprises. |
| SwiftUI code as layout | Collapses declarative data into a host language with state and evaluation; not serializable or statically inspectable as a scene. |
| Imperative widget-builder API | The UI only exists after running code; validation and streaming are harder. |
| CSS selectors and cascade | Recreates document styling defaults and specificity complexity. |
| A generic box tree with alignment props | Loses semantic control names and makes behavior/accessibility attachment harder. |
| A Turing-complete layout language | Makes validation and static analysis impossible and overlaps AppScript. |
| XML | More verbose than needed and still evokes document markup. |

These are prototype trade-offs, not claims that the alternatives are never useful. A low-level canvas or custom drawing escape hatch could exist later without becoming the default layout model.

## What is likely to last, and what is likely to change

**Likely to persist in some form**

- A declarative tree of semantic AppView controls.
- A strict separation between layout structure, appearance, and behavior.
- Named appearance references rather than selector-based document styling.
- Layout data that can be validated without executing app code.
- A small root vocabulary that grows from actual control needs, not from a single universal box.

**Deliberately provisional**

- The exact keywords `scene`, `center`, `label`.
- Brace-and-quote syntax, the `format "name"` property, and comments beginning with `#`.
- Exactly-one-child `center` and the absence of other layout containers.
- The property names and types in APF.
- The fact that APL has no state, bindings, actions, or component reuse yet.
- The choice to keep APF tiny and flat rather than tokenized or state-aware.

The next controls — Button, TextField, List — and the first real Action will expose whether the node form, format references, and grammar still read well. Expect the syntax to change after that test.

## Evidence, limits, and questions for later study

This is a retrospective rationale written after the fact. There was no comparative usability test, no study of AI authoring accuracy, and no evaluation of large or complex UIs. The only completed sample is Hello: one static scene with one label. Claims about human or AI authorability are design intentions, not measured results.

Questions that later study could ask:

- Do authors and AI models generate valid APL more reliably with this syntax than with JSON, YAML, or a SwiftUI-like form?
- Do explicit named formats remain readable as the number of formats grows?
- How much state binding belongs in APL versus APS, and how should that be represented?
- Does avoiding cascade stay workable when themes, states, and variants arrive?
- What component reuse or template mechanism is needed without turning APL into a programming language?
- How well do error messages and static validation guide authors when the grammar grows?
- Which decisions survive the first interactive app — and which were merely convenient for Hello?

Record answers to those questions as new decisions and update the piece docs; do not treat prototype 0's syntax as settled by this rationale.
