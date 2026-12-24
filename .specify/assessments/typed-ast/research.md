# Ricerca dell'idea: AST tipato per Descar

- **Slug**: typed-ast
- **Created**: 2026-12-24
- **Evidence confidence (overall)**: medium
- **Input**: richiesta e output di `speckit-assess-intake` forniti nella conversazione; il file `intake.md` non era presente nel repository.

## Utenti e domanda

- La richiesta esplicita di creare un typed AST costituisce un segnale diretto da parte dello sviluppatore che sta lavorando al compilatore. È un singolo segnale qualitativo, non una misura della domanda degli utenti finali. Non sono disponibili interviste, issue di utenti, telemetria o richieste di integrazione che dimostrino una necessità esterna. (confidence: high per l'esistenza della richiesta; low per la domanda degli utenti)

- Nel frontend corrente il parser restituisce una `CompilationUnit` composta da nodi sintattici. Il `TypeChecker::check` visita l'albero e restituisce `Vec<CompileError>`. I metodi di visita delle espressioni calcolano `Option<Type>`, ma l'API pubblica non restituisce né conserva un albero tipato. Il CLI scarta il risultato semantico oltre alle diagnostiche e restituisce la `CompilationUnit` non tipata. Questa è una lacuna architetturale osservabile, se una fase successiva deve consumare i tipi inferiti senza ripetere l'analisi. [Fonte interna: `type_checker.rs`, `main.rs`, `ast_type.rs`] (confidence: high)

- Il README e il CLI dichiarano opzioni come `--output`, `--optimize` e `--emit-ir`, ma il CLI avverte che tali opzioni sono accettate e non hanno ancora effetto. Al momento non è quindi documentato un backend o un generatore IR che consumi il typed AST. Il beneficio immediato per gli utenti finali non è dimostrato; il possibile beneficio è preparare un'interfaccia semantica stabile per fasi future. [Fonte interna: `README.md`, `crates/descar/src/main.rs`] (confidence: high)

## Precedenti e prior art

### Nel repository

- Esiste già una separazione parziale tra sintassi e semantica: `TypeSyntax` descrive i tipi scritti nel sorgente, mentre `Type` rappresenta i tipi risolti usati dal type checker. `Expr`, `Stmt`, `Parameter` e `CompilationUnit` costituiscono l'AST del parser. Il type checker usa inoltre una `SymbolTable` con scope lessicali e simboli per variabili e funzioni. (confidence: high)

- Il modello attuale preserva gli span sorgente nei nodi. Le espressioni sono rappresentate con enum e nodi ricorsivi `Box`, mentre liste di argomenti, dichiarazioni e statement usano `Vec`. I nomi sono rappresentati con `Arc<str>`. Non è presente un modulo o una suite di test dedicata a un typed AST. (confidence: high)

- Le ricerche delle issue GitHub del repository per “typed AST”, “type checker” e “AST” non hanno restituito issue corrispondenti. L'assenza di risultati non dimostra che non esistano discussioni o decisioni precedenti in altri canali. Non è presente la directory `.specify/assessments/` e quindi non risultano assessment precedenti consultabili in quel percorso. (confidence: medium)

### Compilatori e testi di riferimento

- Aho, Lam, Sethi e Ullman, *Compilers: Principles, Techniques, and Tools*, 2nd edition, Pearson. Il testo tratta l'architettura del frontend, gli alberi sintattici, la traduzione guidata dalla sintassi e l'analisi semantica. È il riferimento teorico primario indicato nella richiesta. La scheda Pearson conferma titolo, edizione e autori. (confidence: high per i dati bibliografici; medium per la pertinenza ai dettagli progettuali) [Pearson](https://www.pearson.com/en-us/subject-catalog/p/compilers-principles-techniques-and-tools/P200000003472)

- Cooper e Torczon, *Engineering a Compiler*, 2nd edition, Morgan Kaufmann. È un riferimento complementare per l'organizzazione delle fasi di compilazione, le rappresentazioni intermedie e l'interfaccia tra frontend e backend. (confidence: high per i dati bibliografici; medium per la pertinenza specifica) [Elsevier](https://shop.elsevier.com/books/engineering-a-compiler/cooper/978-0-12-088478-0)

- Appel e Palsberg, *Modern Compiler Implementation in Java*, 2nd edition, Cambridge University Press. È particolarmente pertinente per la separazione tra sintassi e semantica, le interfacce tra moduli del compilatore, gli AST e l'uso del Visitor pattern. L'introduzione dell'editore esplicita il ruolo degli AST nell'evitare l'accoppiamento tra sintassi e semantica. (confidence: high) [Cambridge University Press](https://www.cambridge.org/core/books/modern-compiler-implementation-in-java/34EACED718B1D6D5237705F9BFD7CD4A)

- Pierce, *Types and Programming Languages*, MIT Press. Non è un manuale di implementazione di AST, ma fornisce le basi formali per giudizi di tipaggio, ricostruzione dei tipi, sottotipi e operatori di tipo. È utile come riferimento per verificare la semantica dei tipi rappresentata nel compilatore. (confidence: high) [MIT Press](https://mitpress.mit.edu/9780262162098/types-and-programming-languages/)

- Rustc distingue esplicitamente AST, HIR, THIR e MIR. Il suo HIR è una rappresentazione più adatta alle analisi del compilatore rispetto alla sintassi originale; il lowering rimuove o desugara costrutti sintattici non necessari alle analisi successive. La documentazione descrive inoltre il passaggio da HIR alla rappresentazione tipata e poi a MIR. Questo precedente mostra che “typed AST” può indicare una rappresentazione separata e successiva all'AST di parsing, non necessariamente l'aggiunta di un campo opzionale a ogni nodo sintattico. (confidence: high) [HIR](https://rustc-dev-guide.rust-lang.org/hir.html), [lowering](https://rustc-dev-guide.rust-lang.org/hir/lowering.html), [overview](https://rustc-dev-guide.rust-lang.org/overview.html), [type representation](https://rustc-dev-guide.rust-lang.org/ty.html)

- OCaml documenta una distinzione analoga tra `Parsetree`, rappresentazione ottenuta dal parser, e `Typedtree`, rappresentazione disponibile dopo il type checking. È un esempio concreto di AST tipato distinto dall'albero di parsing. (confidence: high) [OCaml documentation](https://ocaml.org/docs/metaprogramming)

## Contesto e alternative

- Il problema è interno all'architettura di un compilatore. Le alternative attuali sono: continuare a scartare i tipi inferiti dopo il type checking; ripetere la risoluzione dei tipi nelle fasi successive; oppure introdurre una rappresentazione semantica persistente. Le prime due opzioni evitano il costo iniziale di una nuova rappresentazione, ma non forniscono alle fasi successive un risultato semantico stabile. (confidence: medium, inferenza basata sul codice corrente)

- Rustc e OCaml dimostrano che compilatori reali mantengono rappresentazioni successive all'AST sintattico, ma i loro modelli sono più complessi di Descar. Copiarne direttamente la struttura o il livello di generalità non è giustificato dalla dimensione e dalle funzionalità attuali del linguaggio. (confidence: medium)

## Dati e vincoli

- **Stack**: workspace Cargo Rust 2024, con crate `descar-core`, `descar-cli` e `descar`. La costituzione del repository richiede Rust idiomatico, nessuna dipendenza non necessaria, preferenza per la standard library, test deterministici e assenza di `unsafe` non motivato. (confidence: high) [Cargo.toml](https://github.com/Giuseppe-Bianc/Descar/blob/main/Cargo.toml), [constitution.md](https://github.com/Giuseppe-Bianc/Descar/blob/main/.specify/memory/constitution.md)

- **Toolchain**: la CI esegue stable, beta e nightly su Linux, macOS e Windows. Il workspace imposta `edition = "2024"`, ma non dichiara `rust-version` in `Cargo.toml` e non contiene un file di toolchain bloccato nella root. Al 2026-12-24, la pagina ufficiale degli annunci Rust consultata elenca Rust 1.100.1 come ultima release annunciata, datata 2026-11-27; la release effettiva disponibile al momento dell'implementazione va ricontrollata con il toolchain ufficiale, dato che la richiesta “ultima versione” è mobile. (confidence: high per la matrice CI; medium per la versione esatta alla data di implementazione) [CI workflow](https://github.com/Giuseppe-Bianc/Descar/blob/main/.github/workflows/rust.yml), [Rust releases](https://blog.rust-lang.org/releases/)

- **Costrutti esistenti**: l'AST contiene dichiarazioni di variabili, funzioni e main, blocchi, if/else, while, for, return, break, continue, espressioni binarie e unarie, cast, chiamate, accessi ad array, array literal e riferimenti a variabili. I tipi risolti includono primitivi, custom, array, vector, void e nullptr. (confidence: high) [Expr](https://github.com/Giuseppe-Bianc/Descar/blob/main/crates/descar-core/src/syntax/ast/expr.rs), [Stmt](https://github.com/Giuseppe-Bianc/Descar/blob/main/crates/descar-core/src/syntax/ast/stmt.rs), [Type](https://github.com/Giuseppe-Bianc/Descar/blob/main/crates/descar-core/src/syntax/ast/ast_type.rs)

- **Limiti semantici da chiarire**: `Type::Array` conserva la dimensione come `Expr`; la conversione da `TypeSyntax` a `Type` copia tale espressione senza valutarla né tipizzarla. `Type::Custom` contiene un nome, ma il modello di statement visibile non espone dichiarazioni di struct/enum o alias di tipo. La symbol table contempla un `TypeAlias`, ma ciò non equivale a una grammatica e a una risoluzione complete dei tipi utente. (confidence: high)

- **Compatibilità**: `TypeChecker::check(&[Stmt]) -> Vec<CompileError>` e i tipi AST sono API pubbliche del crate. Cambiare le strutture esistenti può rompere chiamanti e test; i test attuali coprono AST, parser e type checker tramite test di integrazione e snapshot. La necessità di preservare queste API o di introdurre un nuovo entry point è ancora da definire. (confidence: high)

- **Pipeline a valle**: il frontend del CLI oggi restituisce una `CompilationUnit` e non un IR. Le opzioni di output, ottimizzazione ed emissione IR sono ancora indicate come non operative. Non è quindi disponibile un consumatore concreto che definisca già il contratto richiesto dal typed AST. (confidence: high)

## Evidenze contrarie all'idea

- Non è stato dimostrato che utenti o componenti downstream abbiano già bisogno del typed AST. Senza code generation, IR, ottimizzazioni o un altro consumatore, il nuovo albero rischia di diventare una seconda struttura da mantenere senza produrre un beneficio misurabile immediato. (confidence: high)

- Una rappresentazione duplicata dell'AST può aumentare allocazioni, complessità delle conversioni e manutenzione dei visitor. Il costo è particolarmente rilevante se il typed AST replica tutti i nodi sintattici pur senza una differenza semantica utile per ogni nodo. (confidence: medium, inferenza)

- Il sistema dei tipi e la grammatica mostrano ancora aree non definite, in particolare tipi custom, alias e dimensioni degli array. Una rappresentazione “tipata” potrebbe dare un'impressione di completezza che il type checker attuale non garantisce. (confidence: high)

- Non esistono misure di performance che giustifichino l'introduzione di arena, interning aggiuntivo o altre strutture specializzate. (confidence: high)

## Lacune e domande aperte

- [NEEDS CLARIFICATION: “typed AST” significa un secondo albero prodotto dopo il type checking, annotazioni tipate sull'AST esistente, oppure una HIR desugarata?]
- [NEEDS CLARIFICATION: quale consumatore concreto deve leggere la nuova rappresentazione: generatore IR, backend, optimizer, diagnostica o tooling?]
- [NEEDS CLARIFICATION: il risultato deve contenere solo il tipo di ogni espressione oppure anche risoluzione dei nomi, riferimenti stabili a simboli, firme delle funzioni e conversioni implicite?]
- [NEEDS CLARIFICATION: un programma con errori semantici deve produrre un albero parziale con un tipo Error, oppure nessun typed AST?]
- [NEEDS CLARIFICATION: come devono essere rappresentate e validate le dimensioni degli array, soprattutto quando l'espressione non è un literal?]
- [NEEDS CLARIFICATION: quali forme di tipo custom sono effettivamente previste dal linguaggio e dove vengono dichiarate?]
- [NEEDS CLARIFICATION: le API AST pubbliche attuali devono restare compatibili?]
- [NEEDS CLARIFICATION: “ultima versione Rust” significa stable corrente o un MSRV minimo e stabile da dichiarare nel workspace?]

## Fonti

- https://github.com/Giuseppe-Bianc/Descar/blob/main/README.md (host: github.com, policy: allowlisted, letto tramite GitHub)
- https://github.com/Giuseppe-Bianc/Descar/blob/main/crates/descar-core/src/syntax/ast/expr.rs (host: github.com, policy: allowlisted, letto tramite GitHub)
- https://github.com/Giuseppe-Bianc/Descar/blob/main/crates/descar-core/src/syntax/ast/stmt.rs (host: github.com, policy: allowlisted, letto tramite GitHub)
- https://github.com/Giuseppe-Bianc/Descar/blob/main/crates/descar-core/src/syntax/ast/ast_type.rs (host: github.com, policy: allowlisted, letto tramite GitHub)
- https://github.com/Giuseppe-Bianc/Descar/blob/main/crates/descar-core/src/semantic/type_checker.rs (host: github.com, policy: allowlisted, letto tramite GitHub)
- https://github.com/Giuseppe-Bianc/Descar/blob/main/crates/descar-core/src/semantic/symbol_table.rs (host: github.com, policy: allowlisted, letto tramite GitHub)
- https://github.com/Giuseppe-Bianc/Descar/blob/main/crates/descar/src/main.rs (host: github.com, policy: allowlisted, letto tramite GitHub)
- https://github.com/Giuseppe-Bianc/Descar/blob/main/.github/workflows/rust.yml (host: github.com, policy: allowlisted, letto tramite GitHub)
- https://www.pearson.com/en-us/subject-catalog/p/compilers-principles-techniques-and-tools/P200000003472 (host: www.pearson.com, policy: search-result excerpt only; direct fetch not performed)
- https://shop.elsevier.com/books/engineering-a-compiler/cooper/978-0-12-088478-0 (host: shop.elsevier.com, policy: search-result excerpt only; direct fetch not performed)
- https://www.cambridge.org/core/books/modern-compiler-implementation-in-java/34EACED718B1D6D5237705F9BFD7CD4A (host: www.cambridge.org, policy: search-result excerpt only; direct fetch not performed)
- https://mitpress.mit.edu/9780262162098/types-and-programming-languages/ (host: mitpress.mit.edu, policy: search-result excerpt only; direct fetch not performed)
- https://rustc-dev-guide.rust-lang.org/hir.html (host: rustc-dev-guide.rust-lang.org, policy: search-result excerpt only; direct fetch not performed)
- https://rustc-dev-guide.rust-lang.org/hir/lowering.html (host: rustc-dev-guide.rust-lang.org, policy: search-result excerpt only; direct fetch not performed)
- https://rustc-dev-guide.rust-lang.org/overview.html (host: rustc-dev-guide.rust-lang.org, policy: search-result excerpt only; direct fetch not performed)
- https://ocaml.org/docs/metaprogramming (host: ocaml.org, policy: search-result excerpt only; direct fetch not performed)
- https://blog.rust-lang.org/releases/ (host: blog.rust-lang.org, policy: search-result excerpt only; direct fetch not performed)
