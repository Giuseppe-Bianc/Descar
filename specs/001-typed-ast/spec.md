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

Come manutentore del compilatore, voglio che ogni fatto tipizzato resti collegabile alla sorgente e che gli input non validi non siano presentati come programmi completamente tipizzati, così che diagnostica e analisi successive rimangano affidabili.

**Why this priority**: Le informazioni semantiche servono solo se possono essere ricondotte alla sorgente e se un risultato incompleto non viene scambiato per un risultato valido.

**Independent Test**: Eseguire il type checker su input valido e su input con più errori; verificare provenienza delle sorgenti, mantenimento degli errori e assenza di un risultato dichiarato valido nel secondo caso.

**Acceptance Scenarios**:

1. **Given** un nodo tipizzato, **When** viene segnalato o ispezionato, **Then** il suo intervallo sorgente identifica il costrutto corrispondente nell'input originale.
2. **Given** un programma con errori di tipo, **When** il type checker lo analizza, **Then** raccoglie le diagnostiche supportate e non restituisce alcun albero tipizzato per l'unità non valida.
3. **Given** un AST recuperato dopo errori di parsing, **When** il type checker lo riceve, **Then** restituisce soltanto le diagnostiche con la relativa provenienza sorgente e nessun Typed AST per l'unità.

### Edge Cases

- Promozioni numeriche implicite, cast espliciti e assegnamenti composti devono conservare distinti tipo scritto, tipo originario, tipo effettivo e tipo risultante.
- Binding omonimi in scope annidati devono mantenere riferimenti non ambigui alla dichiarazione corretta.
- Array di dimensione fissa, vector e accessi indicizzati devono riportare tipo dell'elemento e informazione sulla dimensione quando definita dalla semantica esistente.
- Espressioni `void` e `nullptr`, valori nulli e funzioni senza valore di ritorno devono essere rappresentati senza fingere che abbiano un tipo ordinario inferito.
- Dichiarazioni, riferimenti o tipi non risolti devono produrre diagnostiche con intervalli sorgente; non devono diventare binding validi nel risultato completo.
- Errori multipli nella stessa unità non devono contaminare un risultato tipizzato valido o interrompere la raccolta delle altre diagnostiche che il type checker già supporta.
- Se l'AST contiene nodi di errore di parsing, il type checker deve restituire soltanto le diagnostiche supportate con provenienza sorgente e nessun Typed AST per l'intera unità.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Il type checker MUST produrre una rappresentazione tipizzata autonoma per ogni unità di compilazione che supera il controllo semantico.
- **FR-002**: La rappresentazione tipizzata MUST avere nodi e informazioni semantiche propri; MUST NOT contenere nodi dell'AST sintattico o richiedere campi di tipo opzionali aggiunti all'AST sintattico.
- **FR-003**: La rappresentazione MUST coprire ogni forma di dichiarazione, istruzione, espressione e tipo attualmente accettata dal parser, incluse dichiarazioni e riferimenti, funzioni, flusso di controllo, operatori, assegnamenti, chiamate, cast, array e vector.
- **FR-004**: Ogni espressione nel risultato completo MUST esporre il proprio tipo risolto e concreto e la propria categoria di valore, equivalente a L-value/R-value secondo la semantica del linguaggio, incluse espressioni letterali, nodi intermedi e risultati di operazioni; nessun nodo valido MUST richiedere una nuova inferenza di tipo.
- **FR-005**: Ogni dichiarazione tipizzata MUST distinguere il tipo dichiarato nella sorgente, il tipo inferito e il tipo effettivo risolto e normalizzato quando tali concetti sono applicabili, e MUST rendere consultabile l'origine dell'informazione di tipo.
- **FR-006**: Ogni uso di variabile, funzione o tipo MUST collegarsi alla dichiarazione risolta tramite un'identità simbolica stabile e non ambigua. L'identità MUST essere stabile all'interno dell'unità tipizzata e deterministica rispetto all'input (stesso input → stessi identificativi); nessuna stabilità è garantita tra unità diverse o tra esecuzioni con input diverso. L'unità tipizzata MUST contenere, per ogni dichiarazione referenziata, i dati dichiarativi minimi necessari a interpretare l'identità senza dipendere dalle tabelle temporanee di simboli e ambiti del type checker: identità, kind (variabile, funzione o tipo), nome, tipo risolto, mutabilità/scrivibilità applicabile e intervallo sorgente della dichiarazione; per le funzioni, anche la firma risolta (tipi dei parametri e tipo di ritorno). Tali dati MUST essere presenti anche per dichiarazioni che seguono l'uso nel traversal (use-before-decl e ricorsione mutua). Tipi e funzioni built-in MUST avere identità riservate nel medesimo spazio degli identificativi, con i relativi dati dichiarativi. Il nome testuale da solo MUST NOT essere l'unico dato per risolvere il binding.
- **FR-007**: Ogni funzione e chiamata MUST rendere consultabili firma risolta, tipi dei parametri, tipo di ritorno e binding chiamato. Per ogni argomento la chiamata MUST registrare il tipo atteso del parametro, il tipo effettivo dell'argomento e l'eventuale conversione applicata (kind coercizione argomento→parametro, secondo FR-008); la relazione argomento→parametro MUST essere consultabile per singolo argomento, non solo come coppia di tipi aggregata.
- **FR-008**: Ogni operazione MUST rendere consultabili operatore risolto, tipi degli operandi, tipo risultante e le conversioni applicate. Ogni conversione MUST essere un fatto registrato con tipo sorgente, tipo di destinazione, kind e intervallo sorgente, collocato sul nodo espressione convertito o su un wrapper sintetico dedicato conforme a FR-011. Ogni conversione MUST essere classificata in un kind esplicito e distinguibile; i kind MUST includere promozione numerica implicita, cast esplicito, coercizione argomento→parametro (FR-007) e conversione del null ove prevista dalla semantica esistente (FR-020); i cast espliciti MUST restare distinguibili dalle conversioni implicite. Un fatto di conversione MUST NOT essere registrato quando tipo sorgente e tipo di destinazione coincidono (conversione di identità); ciò non rimuove l'eventuale nodo cast sorgente, che resta rappresentato secondo FR-003. La lettura di un lvalue in contesto rvalue è rappresentata dalla categoria di valore (FR-004), non come kind di conversione; un eventuale cambiamento di tipo associato è registrato come conversione secondo i kind sopra.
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
