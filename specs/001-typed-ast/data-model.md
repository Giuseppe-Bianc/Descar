# Data Model: Independent Typed AST

## TypedCompilationUnit

The successful semantic result owns the complete representation needed by later compiler phases.

| Field | Meaning | Invariant |
|---|---|---|
| Ordered top-level items | Typed declarations and other retained source constructs, in source order | Preserve parser structure and child order |
| Binding records | Declaration data keyed by BindingId | Include all referenced bindings and built-ins required by the specification |
| Source metadata | Per-node SourceSpan and SyntaxNodeId data | Use the existing location model; mapping is total and deterministic |

The unit does not contain syntax AST nodes, pointers to syntax data, or temporary symbol and scope tables. Binding records remain available independent of their storage order. They do not change which names the existing checker resolves.

## Identity and Source Mapping

| Entity | Data | Rules |
|---|---|---|
| BindingId | Dedicated identity in the shared variable, function, and type identity space | Deterministic for the same input; do not derive from randomized hash values |
| SyntaxNodeId | Opaque identity for one syntax node within a compilation unit | Assigned by stable traversal; stable only within the unit |
| TypedNodeId | Optional identity for a typed node when direct typed-node lookup is useful | Deterministic and distinct from binding identity |

Every typed node has its SourceSpan and SyntaxNodeId. References link to BindingId rather than names. Built-in types and any built-in functions exposed by current semantics use reserved BindingIds. Each opaque custom type name has one unit-level identity. Synthetic conversion facts reuse the source SyntaxNodeId and span and are marked synthetic.

## Typed Declarations and Bindings

A typed declaration preserves the source form and contains the corresponding semantic facts.

- Variable and constant declarations: binding identity, name, writability, written type when present, inferred type when applicable, resolved type, type origin, initializer, and span.
- Function declarations: binding identity, name, parameter records, declared and resolved return type, signature, body, and span.
- Parameters: binding identity, name, declared and resolved type, and span.
- Main function: body and source span, with any binding identity required by existing semantics.
- Binding records: identity, kind, name, resolved type or signature, writability where applicable, and declaration span when a source declaration exists.

A reference to a variable or function carries the resolved BindingId. A function used as a call target is a binding reference, not an ordinary value expression. Declaration data is output metadata only and must not extend source-level visibility.

## Resolved Types and Type Origin

ResolvedType is independent of syntax AST types and covers the existing concrete language types:

- Primitive integer, float, character, string, and boolean types.
- Opaque nominal custom types.
- Fixed-size arrays and dynamic vectors.
- void and nullptr.

A resolved array stores its element type and a TypedArraySize. TypedArraySize preserves resolved numeric size when available and source metadata for other existing forms; it does not add constant evaluation. Existing array-size comparison rules remain authoritative.

TypeOrigin records the applicable source of a declaration type: explicit annotation, inference, literal, resolved declaration, derived operation, or built-in type. Successful expression nodes expose a concrete ResolvedType. Internal unknown or error types cannot appear in the public unit.

## Statements and Expressions

TypedStmt and TypedExpr mirror the constructs supported by the current parser. They retain the same source structure and child order, including if/else-if branches, loop components, return statements, calls, casts, assignments, arrays, and vectors.

Every applicable value expression contains a resolved type and ValueCategory. A variable expression used only as a function-call callee exposes the function binding and signature instead. Assignment nodes contain the target and value facts and whether the target is writable. Compound assignment remains one typed node and contains the operation facts without desugaring.

## Operations and Conversions

Each operation records the resolved operator, operand types, effective types, result type, and applicable conversions.

| Conversion data | Requirement |
|---|---|
| Source and destination type | Both concrete types |
| Kind | Explicit and distinct kind for each existing conversion family |
| Source span and SyntaxNodeId | Link to the original source construct |
| Synthetic marker | True for inserted semantic wrappers or facts, false for written nodes |

Record implicit numeric promotion, explicit casts, argument-to-parameter coercion, null conversion where current semantics require it, and other existing implicit coercions only when they change type. Do not record identity conversions or treat an L-value read as a type conversion.

## Outcome and State

| Input/result | State |
|---|---|
| Parser diagnostics or recovery metadata present | Analyze recovered syntax for supported semantic diagnostics; return no Typed AST |
| Semantic errors present | Return diagnostics and discard the candidate typed result |
| No parser errors or recovery and no semantic errors | Return one complete TypedCompilationUnit |

Parsing diagnostics remain owned by the parser result and are not duplicated by the Type Checker. Internal error and unknown types may support continued analysis but never appear in a successful public result.
