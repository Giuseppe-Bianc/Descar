# Feature Specification: Typed AST

**Feature Branch**: `[001-typed-ast]`

**Created**: 2026-12-25

**Status**: Draft

**Input**: User description: "il tuo compito è creare un typed AST per un compilatore in rust ultima versione usa come riferimento \"Compilers: Principles, Techniques, and Tools, Second Edition, by Alfred V. Aho, Monica S. Lam, Ravi Sethi, and Jeffrey D. Ullman” e libri che trattano di architetture di AST e typed AST e argomenti adiacenti. il typed AST deve esere completamente separato dall AST normale e deve fornire informazioni estremamente dettagliate sulla tipizzazione. il Tyed AST è generato dall Type Checker usa i pattern comuni per i typed AST e evita gli anti-pattern comuni"

## Clarifications

### Session 2026-12-25

- Q: Se il controllo dei tipi rileva errori, cosa deve restituire insieme alle diagnostiche? → A: Solo le diagnostiche; nessun albero tipizzato per l'unità non valida.

### Session 2026-12-26

- Q: Il contratto del Typed AST deve coprire solo i costrutti già supportati da Descar, oppure questa feature deve anche introdurre generici, overload, campi, tipi nullable e riferimenti qualificati? → A: Solo i costrutti già supportati; non introdurre semantica per funzionalità non supportate dal linguaggio.
- Q: Per supportare il recupero dagli errori, dove devono comparire i tipi `Unknown`, non risolti o errati? → A: Solo nello stato interno temporaneo del type checker; nessun Typed AST pubblico per un'unità invalida.
- Q: Dopo il type checking, come deve restare risolvibile ogni riferimento a variabile, parametro o funzione nel Typed AST? → A: Con identificatori stabili e dati dichiarativi necessari contenuti nell'unità tipizzata, senza tabelle temporanee di simboli e ambiti.
- Q: Il Typed AST deve esporre per ogni espressione una categoria di valore, per esempio se rappresenta una destinazione assegnabile o un valore calcolato? → A: Sì; ogni espressione espone una categoria equivalente a L-value/R-value secondo la semantica esistente e le destinazioni indicano anche la scrivibilità.
- Q: Il Typed AST deve contenere anche un grafo dei percorsi di esecuzione e fatti come la raggiungibilità dei rami, oppure deve mantenere i costrutti sorgente tipizzati e lasciare queste analisi a una fase successiva? → A: Mantenere i costrutti sorgente e i relativi fatti di tipo; demandare grafo di flusso e analisi di raggiungibilità a una fase successiva.
- Q: Quali dimensioni può avere un array fisso? → A: Solo un letterale intero non negativo, validato dal checker e salvato come `u64` nel tipo risolto. Identificatori, altre espressioni e valori negativi producono una diagnostica. Il tipo risolto non contiene nodi AST.
- Q: Come vengono trattati i nomi di tipo sconosciuti? → A: Sono errori. Il linguaggio non ha dichiarazioni di tipo, quindi il Typed AST non contiene tipi `Custom` né binding di tipo. `vector<T>` resta valido, mentre `vector` senza argomento è un errore. FR-006 e SC-002 riguardano solo variabili, parametri e funzioni.
- Q: Quali espressioni sono scrivibili? → A: Sono L-value una variabile, un accesso indicizzato a un L-value e un raggruppamento di un L-value. La scrivibilità deriva dalla dichiarazione radice: `var` e parametri sì, `const` no. Tutto il resto è R-value, inclusi letterali, chiamate, cast, assegnamenti, `++` e `--`. Array e vector hanno semantica per valore in assegnamenti, parametri, ritorni e cast. Copiare `nullptr` produce `nullptr`.
- Q: Qual è il contratto di ingresso e uscita del checker? → A: `check(ParsedUnit) -> Result<TypedUnit, Vec<CompileError>>`. `ParsedUnit` è costruibile solo dalla pipeline lexer e parser quando non ci sono diagnostiche.
- Q: Come vengono rappresentate le conversioni implicite? → A: Con un nodo `Convert { from, to, kind }` in inizializzatori, assegnamenti, argomenti, return, operandi binari, assegnamenti composti e conversioni di array o vector. Le regole di promozione restano quelle attuali, incluse quelle tra signed e unsigned, e `kind` indica cambio di segno e possibile perdita di precisione. Negli assegnamenti composti il target è valutato una sola volta e il nodo registra tipo di lettura, tipo dell'operazione e conversione di riscrittura.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Ottenere un programma tipizzato separato (Priority: P1)

Come manutentore del compilatore, voglio che il controllo semantico produca una rappresentazione tipizzata separata dall'albero sintattico, così che il programma originale resti intatto e le fasi successive ricevano un risultato semanticamente verificato.

**Why this priority**: La separazione è il requisito fondante del feature: senza un risultato distinto il compilatore continuerebbe a mescolare sintassi e semantica.

**Independent Test**: Passare al type checker un programma valido e verificare che produca un albero tipizzato traversabile e che l'albero sintattico in ingresso resti invariato.

**Acceptance Scenarios**:

1. **Given** un'unità di compilazione valida, **When** il type checker termina senza errori, **Then** restituisce una rappresentazione tipizzata completa e distinta dall'AST sintattico.
2. **Given** un AST sintattico già costruito, **When** viene prodotto il risultato tipizzato, **Then** nessun nodo o campo di tipizzazione viene aggiunto o modificato nell'AST originale.
3. **Given** un risultato tipizzato valido, **When** una fase successiva lo attraversa, **Then** può leggere le informazioni semantiche richieste senza rieseguire il type checker.

---

### User Story 2 - Consultare informazioni di tipo complete (Priority: P1)

Come manutentore del compilatore, voglio poter consultare tipo risolto, origine del tipo, binding e conversioni per ogni costrutto pertinente, così che le fasi successive non debbano ricostruire decisioni già prese dal controllo semantico.

**Why this priority**: Un albero separato ma privo dei fatti semantici rilevanti non riduce la duplicazione e può portare a decisioni incoerenti nelle fasi successive.

**Independent Test**: Tipizzare programmi rappresentativi con dichiarazioni, scope, operatori, chiamate, array, vector e cast; verificare i fatti semantici e le conversioni su ciascun nodo interessato.

**Acceptance Scenarios**:

1. **Given** un'espressione valida, **When** viene visitata nel risultato tipizzato, **Then** il suo tipo risolto è disponibile senza un campo di tipo assente, sconosciuto o da inferire nuovamente.
2. **Given** una variabile o funzione referenziata, **When** una fase successiva visita il riferimento, **Then** può distinguere la dichiarazione risolta da altri binding omonimi e leggere il tipo e la mutabilità applicabili.
3. **Given** un'espressione con promozione numerica o cast, **When** una fase successiva ne consulta la semantica, **Then** può distinguere i tipi sorgente ed effettivi, la conversione applicata e il tipo risultante.
4. **Given** una chiamata valida, **When** viene visitata, **Then** sono disponibili firma risolta, tipo atteso e tipo effettivo degli argomenti e tipo di ritorno.

---

### User Story 3 - Conservare provenienza e diagnostica (Priority: P2)

Come manutentore del compilatore, voglio che ogni fatto tipizzato resti collegabile alla sorgente e che gli input non validi non siano presentati come programmi completamente tipizzati, così che diagnostica e analisi successive rimangano affidabili.

**Why this priority**: Le informazioni semantiche servono solo se possono essere ricondotte alla sorgente e se un risultato incompleto non viene scambiato per un risultato valido.

**Independent Test**: Eseguire il type checker su input valido e su input con più errori; verificare provenienza delle sorgenti, mantenimento degli errori e assenza di un risultato dichiarato valido nel secondo caso.

**Acceptance Scenarios**:

1. **Given** un nodo tipizzato, **When** viene segnalato o ispezionato, **Then** il suo intervallo sorgente identifica il costrutto corrispondente nell'input originale.
2. **Given** un programma con errori di tipo, **When** il type checker lo analizza, **Then** raccoglie le diagnostiche supportate e non restituisce alcun albero tipizzato per l'unità non valida.
3. **Given** un input con errori di parsing, **When** la pipeline lexer e parser non produce un `ParsedUnit`, **Then** il type checker non viene invocato su quell'input.

### Edge Cases

- Promozioni numeriche implicite, cast espliciti e assegnamenti composti devono conservare distinti tipo scritto, tipo originario, tipo effettivo e tipo risultante.
- Binding omonimi in scope annidati devono mantenere riferimenti non ambigui alla dichiarazione corretta.
- Le dimensioni degli array fissi devono essere letterali interi non negativi validati dal checker e conservati come `u64`; il tipo risolto non contiene nodi AST. Vector e accessi indicizzati riportano il tipo risolto dell'elemento.
- Espressioni `void` e `nullptr`, valori nulli e funzioni senza valore di ritorno devono essere rappresentati senza fingere che abbiano un tipo ordinario inferito.
- Dichiarazioni e riferimenti non risolti, inclusi nomi di tipo sconosciuti, devono produrre diagnostiche con intervalli sorgente; non devono diventare binding validi nel risultato completo. Il linguaggio non dichiara tipi e il Typed AST non contiene tipi `Custom` né binding di tipo; `vector<T>` è valido, ma `vector` senza argomento è un errore.
- Errori multipli nella stessa unità non devono contaminare un risultato tipizzato valido o interrompere la raccolta delle altre diagnostiche che il type checker già supporta.
- Sono L-value una variabile, un accesso indicizzato a un L-value e un raggruppamento di un L-value. La scrivibilità dipende dalla dichiarazione radice: `var` e parametri sono scrivibili, `const` non lo è; tutte le altre espressioni sono R-value, inclusi letterali, chiamate, cast, assegnamenti, `++` e `--`.
- Array e vector hanno semantica per valore in assegnamenti, parametri, ritorni e cast; la copia di `nullptr` produce `nullptr`.
- L'ingresso del checker è `ParsedUnit`, prodotto dalla pipeline lexer e parser solo se non ci sono diagnostiche; il risultato è `Result<TypedUnit, Vec<CompileError>>`.
- Le conversioni implicite sono nodi `Convert { from, to, kind }` nei contesti previsti; gli assegnamenti composti valutano il target una sola volta e registrano separatamente tipo di lettura, tipo dell'operazione e conversione di riscrittura.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Il type checker MUST produrre una rappresentazione tipizzata autonoma per ogni unità di compilazione che supera il controllo semantico.
- **FR-002**: La rappresentazione tipizzata MUST avere nodi e informazioni semantiche propri; MUST NOT contenere nodi dell'AST sintattico o richiedere campi di tipo opzionali aggiunti all'AST sintattico.
- **FR-003**: La rappresentazione MUST coprire ogni forma di dichiarazione, istruzione, espressione e tipo attualmente supportata e semanticamente valida, incluse dichiarazioni e riferimenti a variabili e funzioni, flusso di controllo, operatori, assegnamenti, chiamate, cast, array e vector. Il linguaggio MUST NOT introdurre dichiarazioni di tipo.
- **FR-004**: Ogni espressione nel risultato completo MUST esporre il proprio tipo risolto e concreto e la propria categoria di valore. Sono L-value una variabile, un accesso indicizzato a un L-value e un raggruppamento di un L-value; tutte le altre espressioni sono R-value, inclusi letterali, chiamate, cast, assegnamenti, `++` e `--`. La scrivibilità MUST derivare dalla dichiarazione radice: `var` e parametri sono scrivibili, `const` non è scrivibile. Nessun nodo valido MUST richiedere una nuova inferenza di tipo.
- **FR-005**: Ogni dichiarazione tipizzata MUST distinguere il tipo dichiarato nella sorgente, il tipo inferito e il tipo effettivo risolto e normalizzato quando tali concetti sono applicabili, e MUST rendere consultabile l'origine dell'informazione di tipo.
- **FR-006**: Ogni uso di variabile, parametro o funzione MUST collegarsi alla dichiarazione risolta tramite un'identità simbolica stabile e non ambigua. L'unità tipizzata MUST contenere i dati dichiarativi necessari a interpretare tali identità senza dipendere dalle tabelle temporanee di simboli e ambiti del type checker; il nome testuale da solo MUST NOT essere l'unico dato per risolvere il binding. Il linguaggio MUST NOT avere dichiarazioni di tipo né tipi `Custom` o binding di tipo nel Typed AST. I nomi di tipo sconosciuti MUST produrre una diagnostica; `vector<T>` MUST essere valido e `vector` senza argomento MUST produrre una diagnostica.
- **FR-007**: Ogni funzione e chiamata MUST rendere consultabili firma risolta, tipi dei parametri, tipo di ritorno, binding chiamato e relazione tra tipi degli argomenti e parametri attesi.
- **FR-008**: Ogni operazione MUST rendere consultabili operatore risolto, tipi degli operandi, tipo risultante e promozioni o conversioni implicite applicate. Le conversioni implicite MUST essere rappresentate da nodi `Convert { from, to, kind }` in inizializzatori, assegnamenti, argomenti, return, operandi binari, assegnamenti composti e conversioni di array o vector. `kind` MUST indicare cambio di segno e possibile perdita di precisione. Le regole di promozione MUST restare quelle attuali, incluse quelle tra tipi signed e unsigned; i cast espliciti MUST restare distinguibili dalle conversioni implicite. Negli assegnamenti composti il target MUST essere valutato una sola volta e il nodo MUST registrare il tipo di lettura, il tipo dell'operazione e la conversione di riscrittura.
- **FR-009**: Informazioni per assegnamenti MUST indicare tipo e categoria di valore del valore assegnato, tipo e categoria di valore della destinazione e se la destinazione è scrivibile secondo la semantica del linguaggio. Array e vector MUST avere semantica per valore in assegnamenti, parametri, ritorni e cast. Copiare `nullptr` MUST produrre `nullptr`.
- **FR-010**: Tipi array e vector MUST esporre il tipo risolto dell'elemento. La dimensione di un array fisso MUST essere un letterale intero non negativo, validato dal checker e conservato come `u64` nel tipo risolto; identificatori, altre espressioni e valori negativi MUST produrre una diagnostica. Il tipo risolto MUST NOT contenere nodi AST. Gli accessi MUST esporre il tipo risultante dell'elemento.
- **FR-011**: I nodi tipizzati MUST conservare intervalli sorgente sufficienti a collegarli ai costrutti originali e a localizzare diagnostica e conversioni. La corrispondenza con l'AST sintattico MUST essere ricostruibile dagli intervalli sorgente; il Typed AST MUST NOT conservare riferimenti diretti ai nodi sintattici.
- **FR-012**: Il contratto del checker MUST essere `check(ParsedUnit) -> Result<TypedUnit, Vec<CompileError>>`. `ParsedUnit` MUST essere costruibile solo dalla pipeline lexer e parser quando non ci sono diagnostiche. Se il controllo semantico trova errori, il checker MUST restituire soltanto le diagnostiche con relativa provenienza e MUST NOT restituire un Typed AST per l'unità non valida. Durante il recupero interno il checker MAY rappresentare tipi sconosciuti, non risolti o errati per proseguire l'analisi, ma tali stati MUST NOT comparire in un Typed AST pubblico.
- **FR-013**: Le uniche correzioni semantiche ammesse sono il rifiuto di dimensioni di array fissi che non siano letterali interi non negativi (FR-010), di nomi di tipo sconosciuti e di `vector` senza argomento (FR-006), e delle scritture verso `const` o destinazioni R-value (FR-004). Ogni regola di rifiuto MUST avere almeno un test negativo che verifichi il rifiuto del programma e la diagnostica. Ogni altra regola di inferenza, promozione, compatibilità, binding o controllo del flusso MUST restare invariata.
- **FR-014**: Il Typed AST MUST rappresentare il programma dopo il completamento dell'analisi semantica e della risoluzione dei tipi, prima di qualsiasi lowering specifico del backend. Il risultato MUST essere utilizzabile indipendentemente dall'AST sintattico e dalle tabelle temporanee di simboli e ambiti del type checker, pur mantenendo riferimenti alla sorgente e dati dichiarativi necessari alle fasi successive.
- **FR-015**: La soluzione MUST restare compatibile con il progetto Descar in Rust 2024 e con la versione stabile di Rust supportata dal workspace al momento della compilazione; MUST NOT richiedere una versione specifica più nuova senza una motivazione nel progetto.
- **FR-016**: La rappresentazione MUST evitare stati di successo parziale, riferimenti basati soltanto su nomi, duplicazione non necessaria di tabelle semantiche transitorie e mescolanza tra sintassi sorgente e risultati semantici.
- **FR-017**: Il Typed AST MUST conservare le forme sorgente dei costrutti di controllo supportati e i fatti di tipo delle relative condizioni e dei valori restituiti. MUST NOT includere un grafo di flusso di controllo o fatti di raggiungibilità e analisi di flusso; tali analisi appartengono a una fase successiva.
- **FR-018**: Il controllo semantico MUST determinare e validare i fatti di tipo e di binding; la costruzione del Typed AST MUST registrarli nel risultato senza richiedere nuove risoluzioni o inferenze; il lowering MUST consumare il Typed AST completo come fase successiva e MUST NOT richiedere l'esecuzione del type checker.

### Key Entities *(include if feature involves data)*

- **Unità di compilazione tipizzata**: risultato completo del controllo semantico, ordinato e traversabile senza modificare l'unità sintattica sorgente.
- **Nodo tipizzato**: dichiarazione, istruzione o espressione con forma semantica verificata e provenienza sorgente.
- **Tipo risolto**: tipo concreto assegnato dopo risoluzione e inferenza, distinto dalla forma scritta nella sorgente.
- **Binding risolto**: identità della dichiarazione di variabile, parametro o funzione a cui un riferimento si collega, inclusi tipo e proprietà di accesso pertinenti.
- **Conversione**: decisione semantica esplicita che collega il tipo sorgente al tipo di destinazione, distinguendo cast scritti e conversioni implicite.
- **Diagnostica semantica**: errore riportato dal type checker con messaggio e intervallo sorgente, non parte di un risultato tipizzato dichiarato valido.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Il 100% delle espressioni presenti in unità valide supportate dal parser ha un tipo risolto consultabile nel risultato tipizzato.
- **SC-002**: Il 100% dei riferimenti a variabili, parametri e funzioni nel risultato valido è associato al binding corretto, anche in presenza di nomi omonimi in scope diversi; non sono richiesti binding di tipo.
- **SC-003**: Un consumer successivo può leggere tipi, binding e conversioni dal risultato tipizzato senza ripassare l'AST sintattico né ripetere la risoluzione dei nomi o l'inferenza.
- **SC-004**: Per input con errori, ogni diagnostica prodotta identifica una posizione sorgente e nessun albero incompleto viene riportato come unità tipizzata valida.
- **SC-005**: Il comportamento accettato o rifiutato dal compilatore resta invariato per la suite esistente, salvo le correzioni semantiche elencate in FR-013. Ogni regola di rifiuto elencata in FR-013 è coperta da almeno un test negativo che verifica il rifiuto e la diagnostica; non sono introdotti altri cambiamenti semantici.
- **SC-006**: I manutentori possono ispezionare ogni decisione di tipo rilevante per operatori, chiamate, assegnamenti e conversioni senza doverla ricostruire da regole implicite o ripetere il controllo semantico.
- **SC-007**: Per ogni costrutto di controllo supportato, il risultato conserva il nodo sorgente con le condizioni e i valori restituiti tipizzati e non contiene un grafo di flusso o risultati di raggiungibilità.

## Assumptions

- Il feature riguarda esclusivamente i costrutti già supportati dalla grammatica e dalla semantica Descar; non introduce generici, overload, campi, tipi nullable, riferimenti qualificati, trait, borrow checking o nuove regole di inferenza.
- Il type checker continua a raccogliere più diagnostiche dove già previsto; un'unità con errori non produce un risultato dichiarato completamente tipizzato.
- "Tipo dettagliato" comprende tipo risolto, origine dichiarata o inferita, binding risolto, regole di operatori, conversioni e intervalli sorgente; non richiede una nuova funzionalità del linguaggio.
- La compatibilità Rust richiesta è quella del workspace Descar, che usa l'edizione 2024 e la versione stabile supportata dal progetto; la specifica non fissa un numero di release volatile.
- Le fonti seguenti orientano i confini tra sintassi, semantica e rappresentazioni successive. Servono come riferimenti concettuali e non come schema da copiare:
    - Alfred V. Aho, Monica S. Lam, Ravi Sethi e Jeffrey D. Ullman, *Compilers: Principles, Techniques, and Tools*, 2nd edition, Pearson: https://www.pearson.com/en-us/subject-catalog/p/compilers-principles-techniques-and-tools/P200000003472/9780321486813
    - Andrew W. Appel, *Modern Compiler Implementation in ML*, Cambridge University Press: https://www.cambridge.org/core/books/modern-compiler-implementation-in-ml/C2A59C37468AA8AAD0ADDCE080E3CB5D
    - Keith D. Cooper e Linda Torczon, *Engineering a Compiler*, 2nd edition, Morgan Kaufmann: https://www.sciencedirect.com/science/book/9780120884780
    - Charles N. Fischer, Ron K. Cytron e Richard J. LeBlanc, *Crafting a Compiler*, Pearson: https://www.pearson.com/en-us/subject-catalog/p/crafting-a-compiler/P200000003253
    - *Real World OCaml*, capitolo “The Compiler Frontend: Parsing and Type Checking”, esempio pratico di AST sintattico e informazioni del frontend: https://dev.realworldocaml.org/compiler-frontend.html
    - *The Rust Reference*, fonte aggiornata per il linguaggio Rust: https://doc.rust-lang.org/reference/
