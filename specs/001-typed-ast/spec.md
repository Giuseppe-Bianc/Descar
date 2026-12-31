# Feature Specification: Typed AST

**Feature Branch**: `[001-typed-ast]`

**Created**: 2026-12-25

**Status**: Draft

**Input**: User description: "il tuo compito è creare un typed AST per un compilatore in rust ultima versione usa come riferimento \"Compilers: Principles, Techniques, and Tools, Second Edition, by Alfred V. Aho, Monica S. Lam, Ravi Sethi, and Jeffrey D. Ullman” e libri che trattano di architetture di AST e typed AST e argomenti adiacenti. il typed AST deve esere completamente separato dall AST normale e deve fornire informazioni estremamente dettagliate sulla tipizzazione. il Tyed AST è generato dall Type Checker usa i pattern comuni per i typed AST e evita gli anti-pattern comuni"

## Clarifications

### Session 2026-12-25

- Q: If the type checker finds errors, what must it return with the diagnostics? → A: It must return only the diagnostics. It must not return a Typed AST for the unit that is not valid.
- Q: When the type checker gets a recovered AST that contains parse-error nodes, what result must it return? → A: It must return only the diagnostics. It must not return a Typed AST for the unit that has parse errors.

### Session 2026-12-26

- Q: Must the Typed AST contract include only the constructs that are in Descar at this time? Or must this feature also add generics, overloads, fields, nullable types, and qualified references? → A: Include only the constructs that are in Descar at this time. Do not add semantics for features that the language does not have.
- Q: For error recovery, where must `Unknown`, unresolved, or incorrect types occur? → A: Only in the temporary internal state of the type checker. Do not make a public Typed AST for a unit that is not valid.
- Q: After the type check, how must it stay possible to resolve each unique symbolic identifier in the Typed AST? → A: Use stable identifiers, and put the necessary declaration data in the typed unit. Temporary symbol and scope tables must not be necessary.
- Q: Must the Typed AST give a value category for each expression, for example, an assignment target or a calculated value? → A: Yes. Each expression shows a category equivalent to L-value/R-value, as the language semantics specify at this time. Each assignment target also shows if a write operation is permitted.
- Q: Must the Typed AST also contain a graph of execution paths and facts such as branch reachability? Or must it keep the typed source constructs and let a subsequent phase do these analyses? → A: Keep the source constructs and their type facts. A subsequent phase must make the flow graph and do the reachability analysis.

### Session 2026-12-28

- Q: Must this feature preserve the parser's existing behavior? → A: Yes. Keep the parser's current behavior unchanged, including accepted syntax, syntax AST structure, and parse-error reporting and recovery.
- Q: Should the Typed AST change source-level binding visibility to support function references before declaration and mutual recursion? → A: No. Preserve current binding behavior; declaration data must be available to later phases for references that existing semantics resolve, but this feature must not make previously invalid references valid.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Ottenere un programma tipizzato separato (Priority: P1)

I am the maintainer of the compiler. I want the semantic check to make a typed representation that is separate from the syntax tree. Thus, the original program will not change, and the subsequent phases will get a semantically correct result..

**Why this priority**: The separation is the primary requirement of the feature. If there is no separate result, the compiler will continue to mix syntax and semantics.

**Independent Test**: Give a valid program to the type checker. Make sure that the type checker makes a typed tree that you can traverse. Make sure that the input syntax tree does not change.

**Acceptance Scenarios**:

1. **Given** a valid compilation unit, **When** the type checker completes its analysis without errors,
**Then** the type checker returns a complete typed representation that is separate from the syntax AST.
2. **Given** a completed syntax AST, **When** the type checker makes the typed result,
**Then** the type checker does not add or change type nodes or type fields in the original AST.
3. **Given** a valid typed result, **When** a subsequent phase traverses this result,
**Then** that phase can read the necessary semantic information and does not run the type checker again.

---

### User Story 2 - Consultare informazioni di tipo complete (Priority: P1)

I am a compiler maintainer. For each applicable language construct, I must have access to the resolved type, the type origin, the binding, and the conversions. With this data, the subsequent compiler phases do not have to make the decisions of the semantic check again.

**Why this priority**: A separate tree without the applicable semantic facts does not decrease duplication. It can also cause the subsequent phases to make decisions that do not agree with each other.

**Independent Test**: Do a type check of typical programs that contain declarations, scopes, operators, function calls, arrays, vectors, and type casts; Make sure that the semantic facts and the conversions are correct on each applicable node.

**Acceptance Scenarios**:

1. **Given** a valid expression, **When** the expression is visited in the typed result, **Then** its resolved type is available, with no missing, unknown, or inferred-again type field.
2. **Given** a referenced variable or function, **When** a later phase visits the reference, **Then** it can identify the resolved declaration from other bindings with the same name and read the applicable type and mutability.
3. **Given** an expression with a numeric promotion or cast, **When** a later phase checks its semantics, **Then** it can identify the source types, the effective types, the conversion applied, and the resulting type.
4. **Given** a valid call, **When** the call is visited, **Then** the resolved signature, the expected and actual argument types, and the return type are available.

---

### User Story 3 - Conservare provenienza e diagnostica (Priority: P2)

As a compiler maintainer, I want each typed fact to remain linked to its source, and invalid inputs to not be reported as fully typed programs, so that diagnostics and later analysis remain reliable.

**Why this priority:** Semantic information is useful only if it can be traced back to its source and incomplete results are not treated as valid results.

**Independent Test:** Run the type checker on valid input and on input with multiple errors. Verify that source information is preserved, all errors are retained, and the second case is not reported as a valid result.

**Acceptance Scenarios**:

1. **Given** a typed node, **When** it is reported or inspected, **Then** its source range identifies the corresponding construct in the original input.
2. **Given** a program with type errors, **When** the type checker analyses it, **Then** it collects the supported diagnostics and returns no Typed AST for the invalid unit.
3. **Given** an AST recovered after parsing errors, **When** the type checker receives it, **Then** it returns only diagnostics with their source information and no Typed AST for the unit.

### Edge Cases

- Implicit numeric promotions, explicit casts, and compound assignments must preserve the written type, original type, effective type, and resulting type as separate values.
- Identically named bindings in nested scopes must maintain unambiguous references to the correct declaration.
- Fixed-size arrays, vectors, and indexed accesses must include the element type and size information, when defined by the existing semantics.
- `void` and `nullptr` expressions, null values, and functions with no return value must be represented without assigning them an inferred ordinary type.
- Unresolved declarations and variable or function references must produce diagnostics with source ranges; they must not become valid bindings in the complete result. A custom type name accepted without a source declaration by the existing semantics (for example, `Record`) is not unresolved and MUST be represented and linked to an opaque type identity as specified in FR-006.
- Multiple errors in the same compilation unit must not affect a valid typed result or stop the collection of other diagnostics already supported by the type checker.
- If the AST contains parsing error nodes, the type checker must return only diagnostics supported by source information. It must not return a Typed AST for the entire compilation unit.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The type checker MUST generate a standalone typed representation for each compilation unit that passes semantic analysis.
- **FR-002**: The typed representation MUST have its own nodes and semantic information. It MUST NOT contain nodes from the syntax AST or require optional type fields to be added to the syntax AST.
- **FR-003**: The typed representation MUST support every declaration, statement, expression, and type form currently accepted by the parser. This includes declarations and references, functions, control flow, operators, assignments, function calls, casts, arrays, and vectors.
- **FR-004**: Each expression in the complete typed representation MUST provide its resolved and concrete type and its value category, according to the language semantics (equivalent to L-value/R-value). This requirement applies to literals, intermediate nodes, and operation results. A variable expression used solely as a function-call callee is a function-binding reference, not a value expression, and is exempt from a standalone expression type and value category; it MUST expose the resolved function binding and signature required by FR-006 and FR-007. The enclosing call expression MUST have its resolved return type and value category. No valid node MUST require further type inference.
- **FR-005**: Each typed declaration MUST distinguish between the type declared in the source, the inferred type, and the actual type after resolution and normalization, where applicable. It MUST also make the origin of the type information available for inspection.
- **FR-006**: Each use of a variable, function, or type MUST link to a stable and unambiguous semantic identity. Variable and function uses MUST link to the resolved declaration through that identity. Custom type names accepted without a source declaration by the existing semantics (for example, `Record`) MUST retain their name as an opaque nominal type and link to an opaque custom-type identity in the typed unit. All uses of the same custom type name in a unit MUST share an identity; distinct custom type names MUST have distinct identities. This identity is typed-result metadata only: it MUST NOT imply a source declaration or change the existing type compatibility or binding behavior (FR-013). The identity MUST be stable within the typed unit and deterministic for a given input (same input → same identifiers). No stability is required across different units or across executions with different inputs. The typed unit MUST contain the minimum declaration data that is necessary to interpret each referenced declaration or opaque type identity without access to the type checker's temporary symbol and scope tables. This data MUST include:
    - Identity.
    - Kind (variable, function or type).
    - Name.
    - Resolved type.
    - Mutability or writability, where applicable.
    - Source range of the declaration, when it has a source declaration. A built-in or opaque custom type identity without a source declaration has no declaration range; each use MUST retain its source range under FR-011.
For functions, the data MUST also include the resolved signature (parameter types and return type).
The typed unit MUST contain declaration data for every binding referenced in a successful result, whether the corresponding declaration record is stored before or after the reference node in the typed unit. This requirement concerns output availability only; it MUST NOT change current source-order binding visibility or make previously invalid use-before-declaration or mutual-recursion patterns valid.
Built-in types and functions MUST have reserved identities in the same identifier space. Their declaration data MUST also be available.
The text name alone MUST NOT be the only data used to resolve a binding.
- **FR-007**: Each function and call MUST make the following information available for inspection: the resolved signature, parameter types, return type, and called binding. For each argument, the call MUST record:
    - The expected parameter type.
    - The actual argument type.
    - Any conversion applied, including the argument-to-parameter coercion kind, as defined in FR-008.
The argument-to-parameter relationship MUST be available for inspection for each individual argument. It MUST NOT be available only as an aggregated pair of types.
- **FR-008**: Each operation MUST provide access to the resolved operator, the types of the operands, the resulting type, and the conversions applied. Each conversion MUST be recorded as a fact. This fact MUST include the source type, destination type, kind, and source range. It MUST be attached to the converted expression node or to a dedicated synthetic wrapper that complies with FR-011. Each conversion MUST have an explicit and distinct kind. The kinds MUST include:
    - Implicit numeric promotion.
    - Explicit cast.
    - Argument-to-parameter coercion (FR-007).
    - Null conversion, where required by the existing semantics (FR-020).
Explicit casts MUST remain distinguishable from implicit conversions. A conversion fact MUST NOT be recorded when the source type and destination type are the same (identity conversion). This rule MUST NOT remove the original cast node. The cast node MUST remain represented as specified in FR-003. The reading of an lvalue in an rvalue context MUST be represented by the value category (FR-004), not as a conversion kind. Any associated type change MUST be recorded as a conversion using one of the kinds listed above.
- **FR-009**: Assignment information MUST specify the type and value category of the assigned value, the type and value category of the target, and whether the target is writable according to the language semantics. A compound assignment MUST be represented by a single typed node. This node MUST preserve the source form and combine the operation facts (resolved operator, operands, resulting type, and conversions according to FR-008) with the assignment facts (target, assigned value, and writability). The target read MUST be represented according to its value category (FR-004), including any conversions required by FR-008.
- **FR-010**: Array and vector types MUST expose the resolved element type. Array types MUST also retain the resolved size, when available. Element access operations MUST expose the resulting element type.
- **FR-011**: Typed nodes MUST retain sufficient source spans to link them to the original constructs and to locate diagnostics and conversions. The span model MUST use the model defined in the project's `location` module. The mapping from typed AST nodes to syntax AST nodes MUST be a total and deterministic function. To make this mapping reproducible, the Typed AST MAY retain opaque syntax node identifiers that are stable within the compilation unit and do not require changes to the syntax AST. The Typed AST MUST NOT retain in-memory pointers or references to syntax AST nodes. Synthetic facts (for example, implicit conversions) MUST inherit the span of the source construct, MUST be marked as synthetic, and MUST map to the syntax node of the source construct.
- **FR-012**: The caller MUST provide the type checker with the parsing result (the syntax AST and the parsing error status). If the type check finds type errors, or if the parsing status indicates errors, even if the AST has been recovered, the type checker MUST NOT return a Typed AST for the invalid unit. It MUST return only the supported semantic diagnostics, with their source information. For units with parsing errors, the type checker MUST continue the semantic analysis on the recovered AST to collect additional supported semantic diagnostics (analyze-and-discard). It MUST NOT return a Typed AST. The type checker MUST NOT report again the parsing diagnostics already provided by the caller. During internal recovery, the type checker MAY use unknown, unresolved, or error types to continue the analysis. However, these states MUST NOT appear in a public Typed AST. If the AST contains parsing error nodes, even when the provided parsing status indicates no errors, the type checker MUST detect this inconsistency, MUST treat the unit as invalid, and MUST report it with a diagnostic.
- **FR-013**: Typing MUST keep the semantic rules and results already defined by the compiler. This feature MUST preserve the parser's current behavior, including which inputs it accepts or rejects, the syntax AST structure it produces, and its parse-error reporting and recovery. It MUST NOT add new language constructs or change the rules for inference, promotion, compatibility, binding, or flow control.
- **FR-014**: The Typed AST MUST represent the program after semantic analysis and type resolution are complete, and before any backend-specific lowering. The result MUST be usable independently of the syntax AST and the temporary symbol and scope tables of the type checker. It MUST retain source references and the declaration data required by subsequent stages.
- **FR-015**: The solution MUST be compatible with the Descar project in Rust 2024 and with the stable Rust version supported by the workspace at build time. It MUST NOT require a newer Rust version without a documented justification in the project.
- **FR-016**: The representation MUST NOT show partial success states. It MUST NOT resolve bindings based only on names. It MUST NOT store the type checker's scope stack or temporary symbol and scope tables as persistent lookup structures. It MUST NOT mix source syntax nodes with semantic results.Valid nodes MUST NOT expose optional, missing, or inferred types. Declarative data contained in the unit, as specified in FR-006, is permitted and does not constitute duplication of temporary tables.
- **FR-017**: The Typed AST MUST preserve supported control constructs in a structure that is isomorphic to the syntax AST produced by the parser. Each control node in the syntax AST MUST correspond to exactly one typed control node, with the same children in the same order, except for synthetic facts (FR-008, FR-011). Else-if chains and separate loop components (for example, initialization, condition, and step), where supported by the parser, MUST preserve the exact structure produced by the parser. The compiler MUST NOT desugar, flatten, or restructure these constructs. The Typed AST MUST preserve the type facts for the related conditions and return values. The Typed AST MUST NOT contain a control-flow graph or reachability or flow-analysis facts. These analyses MUST be part of a later phase. This prohibition MUST apply to the recording of flow facts in the Typed AST result. It MUST NOT prevent the compiler from performing the semantic checks already defined in FR-013. The compiler MUST continue to perform these checks. Their results MUST remain diagnostics and MUST NOT produce flow facts in the Typed AST.
- **FR-018**: The semantic check MUST identify and validate type and binding facts. The Typed AST construction MUST record these facts in the result without requiring new resolutions or inferences.
- **FR-019**: The Typed AST MUST contain all type, binding, and conversion information that the later stages need for lowering. The lowering process MUST NOT need to run the type checker again, read the syntactic AST again, or access temporary symbol and scope tables. Compliance with this requirement MUST be verified by SC-003. The implementation or migration of the lowering process is outside the scope of this feature.
- **FR-020**: The Typed AST type system MUST include `void` and the type of `nullptr` as distinct concrete types. These types MUST satisfy FR-004 without being treated as ordinary inferred types. The compatibility and conversion rules that apply to these types MUST remain unchanged from those defined by the existing semantic analysis. The system MUST record these rules in accordance with FR-008. Function calls with a `void` return type MUST be represented as expressions of type `void` with an R-value category. The statement “does not introduce … nullable types” in the Assumptions section means that no new nullability features are introduced. It does not exclude the representation of null values already supported by the language.

### Key Entities *(include if feature involves data)*

- **Typed Compilation Unit**: Complete result of semantic analysis. It is ordered and can be traversed without changing the source syntax unit.
- **Typed Node**: Declaration, statement, or expression with a verified semantic structure and source location.
- **Resolved Type**: Concrete type assigned after type resolution and inference. It is distinct from the type written in the source code.
- **Resolved Binding**: Identity of the variable, function, or type declaration linked to a reference. It includes the relevant type and access properties.
- **Conversion**: Recorded semantic decision that links a source type to a target type. It has an explicit and distinct kind for written casts and implicit conversions, and a source range, in accordance with FR-008.
- **Semantic Diagnostic**: Error reported by the type checker. It includes a message and a source range. It is not part of a typed result that is declared valid.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100% of value expressions in valid units supported by the parser have a resolved type that can be accessed in the typed result. Variable expression nodes used solely as function-call callees are excluded; their function binding and signature are accessible as required by FR-006 and FR-007.
- **SC-002**: 100% of variable and function references in a valid result are linked to the correct declaration binding, including when names are identical in different scopes. Every accepted custom type use is linked to the unit-level opaque identity for its name as specified in FR-006.
- **SC-003**: A downstream consumer can access types, bindings, and conversions from the typed result without parsing the syntax AST again or repeating name resolution or type inference.
- **SC-004**: For input with errors, each diagnostic identifies a source location. No incomplete tree is reported as a valid typed unit.
- **SC-005**: The parser produces the same accepted or rejected outcomes, syntax AST structure, parse diagnostics, and recovery behavior as before this feature. The compiler also keeps the same accept or reject behavior for the existing test suite of programs and semantic cases. The only changes concern the availability of the typed result.
- **SC-006**: Maintainers can inspect each relevant type decision for operators, function calls, assignments, and conversions. They do not need to reconstruct these decisions from implicit rules or repeat semantic checks.
- **SC-007**: For each supported control-flow construct, the typed result contains a typed node that preserves the structure of the source construct. This node contains type information for its conditions and returned values. It does not contain syntax AST nodes, control-flow graphs, or reachability information.

## Assumptions

- The feature applies only to constructs already supported by the Descar grammar and semantics. It does not introduce generics, overloading, fields, nullable types, qualified references, traits, borrow checking, or new type inference rules.
- The type checker continues to collect multiple diagnostics where this is already supported. A compilation unit that contains errors MUST NOT produce a result that is declared to be fully type-checked.
- "Detailed type information" includes the resolved type, its declared or inferred origin, the resolved binding, operator rules, conversions, and source ranges. It does not require any new language feature.
- Rust compatibility MUST match the Descar workspace. The workspace uses the Rust 2024 edition and the stable Rust version supported by the project. This specification does not define a specific release number that may become outdated.
- The following sources define conceptual boundaries between syntax, semantics, and later representations. They serve as conceptual references. They MUST NOT be copied as design specifications:
    - Alfred V. Aho, Monica S. Lam, Ravi Sethi, and Jeffrey D. Ullman, *Compilers: Principles, Techniques, and Tools*, 2nd edition, Pearson: <https://www.pearson.com/en-us/subject-catalog/p/compilers-principles-techniques-and-tools/P200000003472/9780321486813>
    - Andrew W. Appel, *Modern Compiler Implementation in ML*, Cambridge University Press: <https://www.cambridge.org/core/books/modern-compiler-implementation-in-ml/C2A59C37468AA8AAD0ADDCE080E3CB5D>
    - Keith D. Cooper and Linda Torczon, *Engineering a Compiler*, 2nd edition, Morgan Kaufmann: <https://www.sciencedirect.com/science/book/9780120884780>
    - Charles N. Fischer, Ron K. Cytron, and Richard J. LeBlanc, *Crafting a Compiler*, Pearson: <https://www.pearson.com/en-us/subject-catalog/p/crafting-a-compiler/P200000003253>
    - *Real World OCaml*, chapter “The Compiler Frontend: Parsing and Type Checking”. This chapter provides a practical example of a syntactic AST and frontend information: <https://dev.realworldocaml.org/compiler-frontend.html>
    - *The Rust Reference*, the current reference for the Rust language: <https://doc.rust-lang.org/reference/>
