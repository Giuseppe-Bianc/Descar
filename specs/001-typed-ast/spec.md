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
- Unresolved declarations, references, or types must produce diagnostics with source ranges. They must not become valid bindings in the complete result.
- Multiple errors in the same compilation unit must not affect a valid typed result or stop the collection of other diagnostics already supported by the type checker.
- If the AST contains parsing error nodes, the type checker must return only diagnostics supported by source information. It must not return a Typed AST for the entire compilation unit.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The type checker MUST generate a standalone typed representation for each compilation unit that passes semantic analysis.
- **FR-002**: The typed representation MUST have its own nodes and semantic information. It MUST NOT contain nodes from the syntax AST or require optional type fields to be added to the syntax AST.
- **FR-003**: The typed representation MUST support every declaration, statement, expression, and type form currently accepted by the parser. This includes declarations and references, functions, control flow, operators, assignments, function calls, casts, arrays, and vectors.
- **FR-004**: Each expression in the complete typed representation MUST provide its resolved and concrete type and its value category, according to the language semantics (equivalent to L-value/R-value). This requirement applies to literals, intermediate nodes, and operation results. No valid node MUST require further type inference.
- **FR-005**: Each typed declaration MUST distinguish between the type declared in the source, the inferred type, and the actual type after resolution and normalization, where applicable. It MUST also make the origin of the type information available for inspection.
- **FR-006**: Each use of a variable, function or type MUST link to the resolved declaration through a stable and unambiguous symbol identity. The identity MUST be stable within the typed unit and deterministic for a given input (same input → same identifiers). No stability is required across different units or across executions with different inputs. The typed unit MUST contain the minimum declaration data that is necessary to interpret each referenced declaration without access to the type checker's temporary symbol and scope tables. This data MUST include:
    - Identity.
    - Kind (variable, function or type).
    - Name.
    - Resolved type.
    - Mutability or writability, where applicable.
    - Source range of the declaration.
For functions, the data MUST also include the resolved signature (parameter types and return type).
This data MUST also be available for declarations that appear after the use in the traversal order (use-before-declaration and mutual recursion).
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
- **FR-009**: Informazioni per assegnamenti MUST indicare tipo e categoria di valore del valore assegnato, tipo e categoria di valore della destinazione e se la destinazione è scrivibile secondo la semantica del linguaggio. Un assegnamento composto MUST essere rappresentato da un unico nodo tipizzato che conserva la forma sorgente e combina i fatti di operazione (operatore risolto, operandi, tipo risultante e conversioni secondo FR-008) con i fatti di assegnamento (destinazione, valore assegnato, scrivibilità); la lettura della destinazione MUST essere rappresentata secondo la categoria di valore (FR-004) e le eventuali conversioni secondo FR-008.
- **FR-010**: Tipi array e vector MUST esporre il tipo risolto dell'elemento; gli array MUST inoltre conservare la dimensione risolta quando disponibile e gli accessi MUST esporre il tipo risultante dell'elemento.
- **FR-011**: I nodi tipizzati MUST conservare intervalli sorgente sufficienti a collegarli ai costrutti originali e a localizzare diagnostica e conversioni; il modello di span MUST essere quello del modulo `location` del progetto. La corrispondenza con l'AST sintattico MUST essere una funzione totale e deterministica dai nodi tipizzati ai nodi sintattici; per renderla ricostruibile il Typed AST MAY conservare identificatori sintattici opachi, stabili nell'unità di compilazione, che non richiedano modifiche all'AST sintattico. Il Typed AST MUST NOT conservare puntatori o riferimenti in-memory ai nodi sintattici. I fatti sintetici (ad esempio conversioni implicite) MUST ereditare lo span del costrutto origine, MUST essere marcati come sintetici e MUST corrispondere al nodo sintattico del costrutto origine.
- **FR-012**: Il chiamante MUST fornire al type checker l'esito del parsing (AST sintattico e stato degli errori di parsing). Se il controllo trova errori di tipo, oppure lo stato del parsing indica errori (anche se l'AST è stato recuperato), il type checker MUST NOT restituire un Typed AST per l'unità non valida e MUST restituire le sole diagnostiche semantiche supportate con la relativa provenienza sorgente. Sulle unità con errori di parsing il type checker MUST proseguire l'analisi semantica sull'AST recuperato per raccogliere le diagnostiche semantiche aggiuntive supportate (analyze-and-discard), senza mai restituire un Typed AST. Il type checker MUST NOT ri-emettere le diagnostiche di parsing già fornite dal chiamante. Durante il recupero interno il type checker MAY rappresentare tipi sconosciuti, non risolti o errati per proseguire l'analisi, ma tali stati MUST NOT comparire in un Typed AST pubblico. Se l'AST contiene nodi di errore di parsing anche quando lo stato fornito indica assenza di errori, il type checker MUST rilevare l'incoerenza, MUST trattare l'unità come non valida e MUST segnalarla con una diagnostica.- **FR-013**: La tipizzazione MUST mantenere le regole e i risultati semantici già definiti dal compilatore; la feature MUST NOT introdurre nuovi costrutti del linguaggio o cambiare le regole di inferenza, promozione, compatibilità, binding o controllo del flusso.
- **FR-014**: Il Typed AST MUST rappresentare il programma dopo il completamento dell'analisi semantica e della risoluzione dei tipi, prima di qualsiasi lowering specifico del backend. Il risultato MUST essere utilizzabile indipendentemente dall'AST sintattico e dalle tabelle temporanee di simboli e ambiti del type checker, pur mantenendo riferimenti alla sorgente e dati dichiarativi necessari alle fasi successive.
- **FR-015**: La soluzione MUST restare compatibile con il progetto Descar in Rust 2024 e con la versione stabile di Rust supportata dal workspace al momento della compilazione; MUST NOT richiedere una versione specifica più nuova senza una motivazione nel progetto.
- **FR-016**: La rappresentazione MUST NOT presentare stati di successo parziale, MUST NOT risolvere binding basandosi soltanto su nomi, MUST NOT persistere lo stack degli ambiti o le tabelle temporanee di simboli e ambiti del type checker come strutture di ricerca persistenti, e MUST NOT mescolare nodi di sintassi sorgente con risultati semantici. I nodi validi MUST NOT esporre tipi opzionali, assenti o da inferire nuovamente. I dati dichiarativi contenuti nell'unità secondo FR-006 sono ammessi e non costituiscono duplicazione di tabelle transitorie.
- **FR-017**: Il Typed AST MUST conservare i costrutti di controllo supportati in forma strutturalmente isomorfa all'AST sintattico prodotto dal parser: a ogni nodo sintattico di controllo MUST corrispondere esattamente un nodo tipizzato di controllo con i medesimi figli nel medesimo ordine, al netto dei fatti sintetici (FR-008, FR-011); le catene else-if e le componenti separate dei cicli (ad esempio init/condizione/step), ove supportate dal parser, MUST conservare la struttura esatta da esso prodotta, senza desugaring, appiattimento o ristrutturazione. Il Typed AST MUST conservare i fatti di tipo delle relative condizioni e dei valori restituiti. MUST NOT includere un grafo di flusso di controllo né fatti di raggiungibilità o di analisi di flusso; tali analisi appartengono a una fase successiva. Tale divieto MUST essere inteso come divieto di registrare fatti di flusso nel risultato, non come soppressione dei controlli semantici già definiti dal compilatore (FR-013): quei controlli MUST continuare a essere eseguiti e i loro esiti MUST restare diagnostiche, senza produrre fatti di flusso nel Typed AST.- **FR-018**: Il controllo semantico MUST determinare e validare i fatti di tipo e di binding; la costruzione del Typed AST MUST registrarli nel risultato senza richiedere nuove risoluzioni o inferenze.
- **FR-019**: Il Typed AST MUST essere completo rispetto alle fasi successive: MUST contenere tutti i fatti di tipo, binding e conversione necessari a un lowering successivo, senza che questo debba rieseguire il type checker, rileggere l'AST sintattico o consultare le tabelle temporanee di simboli e ambiti. La completezza MUST essere verificata tramite SC-003. L'implementazione o la migrazione del lowering è esplicitamente fuori perimetro per questa feature.
- **FR-020**: Il sistema dei tipi del Typed AST MUST includere `void` e il tipo di `nullptr` come tipi concreti distinti, che soddisfano FR-004 senza essere trattati come tipi ordinari inferiti; le regole di compatibilità e le conversioni che li coinvolgono MUST restare quelle già definite dal controllo semantico esistente e MUST essere registrate secondo FR-008. Le chiamate a funzione con tipo di ritorno `void` MUST essere rappresentate come espressioni di tipo `void` con categoria di valore R-value. La clausola «non introduce … tipi nullable» nelle Assumptions si riferisce all'assenza di nuove funzionalità di nullabilità, non alla rappresentazione dei valori nulli già supportati dal linguaggio.

### Key Entities *(include if feature involves data)*

- **Unità di compilazione tipizzata**: risultato completo del controllo semantico, ordinato e traversabile senza modificare l'unità sintattica sorgente.
- **Nodo tipizzato**: dichiarazione, istruzione o espressione con forma semantica verificata e provenienza sorgente.
- **Tipo risolto**: tipo concreto assegnato dopo risoluzione e inferenza, distinto dalla forma scritta nella sorgente.
- **Binding risolto**: identità della dichiarazione di variabile, funzione o tipo a cui un riferimento si collega, inclusi tipo e proprietà di accesso pertinenti.
- **Conversione**: decisione semantica registrata che collega il tipo sorgente al tipo di destinazione, con kind esplicito e distinguibile (cast scritti vs conversioni implicite) e intervallo sorgente, conforme a FR-008.
- **Diagnostica semantica**: errore riportato dal type checker con messaggio e intervallo sorgente, non parte di un risultato tipizzato dichiarato valido.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Il 100% delle espressioni presenti in unità valide supportate dal parser ha un tipo risolto consultabile nel risultato tipizzato.
- **SC-002**: Il 100% dei riferimenti a variabili, funzioni e tipi nel risultato valido è associato al binding corretto, anche in presenza di nomi omonimi in scope diversi.
- **SC-003**: Un consumer successivo può leggere tipi, binding e conversioni dal risultato tipizzato senza ripassare l'AST sintattico né ripetere la risoluzione dei nomi o l'inferenza.
- **SC-004**: Per input con errori, ogni diagnostica prodotta identifica una posizione sorgente e nessun albero incompleto viene riportato come unità tipizzata valida.
- **SC-005**: Il comportamento accettato o rifiutato dal compilatore resta invariato per la suite esistente di programmi e casi semantici; le sole differenze riguardano la disponibilità del risultato tipizzato.
- **SC-006**: I manutentori possono ispezionare ogni decisione di tipo rilevante per operatori, chiamate, assegnamenti e conversioni senza doverla ricostruire da regole implicite o ripetere il controllo semantico.
- **SC-007**: Per ogni costrutto di controllo supportato, il risultato tipizzato contiene un nodo tipizzato che preserva la forma del costrutto sorgente, con i fatti di tipo delle relative condizioni e dei valori restituiti; non contiene nodi dell'AST sintattico, grafi di flusso o fatti di raggiungibilità.

## Assumptions

- Il feature riguarda esclusivamente i costrutti già supportati dalla grammatica e dalla semantica Descar; non introduce generici, overload, campi, tipi nullable, riferimenti qualificati, trait, borrow checking o nuove regole di inferenza.
- Il type checker continua a raccogliere più diagnostiche dove già previsto; un'unità con errori non produce un risultato dichiarato completamente tipizzato.
- "Tipo dettagliato" comprende tipo risolto, origine dichiarata o inferita, binding risolto, regole di operatori, conversioni e intervalli sorgente; non richiede una nuova funzionalità del linguaggio.
- La compatibilità Rust richiesta è quella del workspace Descar, che usa l'edizione 2024 e la versione stabile supportata dal progetto; la specifica non fissa un numero di release volatile.
- Le fonti seguenti orientano i confini tra sintassi, semantica e rappresentazioni successive. Servono come riferimenti concettuali e non come schema da copiare:
    - Alfred V. Aho, Monica S. Lam, Ravi Sethi e Jeffrey D. Ullman, *Compilers: Principles, Techniques, and Tools*, 2nd edition, Pearson: <https://www.pearson.com/en-us/subject-catalog/p/compilers-principles-techniques-and-tools/P200000003472/9780321486813>
    - Andrew W. Appel, *Modern Compiler Implementation in ML*, Cambridge University Press: <https://www.cambridge.org/core/books/modern-compiler-implementation-in-ml/C2A59C37468AA8AAD0ADDCE080E3CB5D>
    - Keith D. Cooper e Linda Torczon, *Engineering a Compiler*, 2nd edition, Morgan Kaufmann: <https://www.sciencedirect.com/science/book/9780120884780>
    - Charles N. Fischer, Ron K. Cytron e Richard J. LeBlanc, *Crafting a Compiler*, Pearson: <https://www.pearson.com/en-us/subject-catalog/p/crafting-a-compiler/P200000003253>
    - *Real World OCaml*, capitolo “The Compiler Frontend: Parsing and Type Checking”, esempio pratico di AST sintattico e informazioni del frontend: <https://dev.realworldocaml.org/compiler-frontend.html>
    - *The Rust Reference*, fonte aggiornata per il linguaggio Rust: <https://doc.rust-lang.org/reference/>
