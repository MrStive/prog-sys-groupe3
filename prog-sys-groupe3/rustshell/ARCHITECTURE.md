# Architecture technique RustShell

## Vue d'ensemble

```
┌─────────────────────────────────────────────────────┐
│             main.rs - Boucle REPL                   │
│  ┌──────────────────────────────────────────────┐  │
│  │ 1. Afficher le prompt                        │  │
│  │ 2. Lire la ligne d'entrée                    │  │
│  │ 3. Appeler lexer → parser → executor         │  │
│  │ 4. Ajouter à l'historique                    │  │
│  └──────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────┘
              ↓
┌─────────────────────────────────────────────────────┐
│             lexer.rs - Tokenisation                  │
│  Input:  "ls -la | grep .txt > output.txt"          │
│  Output: [Word("ls"), Word("-la"), Pipe,            │
│           Word("grep"), Word(".txt"), ...           │
└─────────────────────────────────────────────────────┘
              ↓
┌─────────────────────────────────────────────────────┐
│             parser.rs - Parsing d'AST                │
│  Input:  Tokens                                     │
│  Output: Vec<Pipeline>                              │
│          └─ Pipeline                                │
│             ├─ SimpleCommand { program, args, ... }│
│             ├─ SimpleCommand { ... }                │
│             └─ SimpleCommand { ... }                │
└─────────────────────────────────────────────────────┘
              ↓
┌─────────────────────────────────────────────────────┐
│          executor.rs - Exécution                     │
│  ┌──────────────────────────────────────────────┐  │
│  │ execute_simple()  → Commande unique          │  │
│  │ execute_piped()   → Chaîne avec pipes        │  │
│  └──────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────┘
         ↙        ↓         ↘
    ┌────────┐ ┌──────┐ ┌──────────┐
    │builtins│ │fork/ │ │redirect. │
    │execute │ │exec  │ │fichiers  │
    └────────┘ └──────┘ └──────────┘
```

## Modules principaux

### 1. **lexer.rs** - Tokenisation

**Responsabilité**: Transformer une chaîne d'entrée en tokens.

```rust
pub enum Token {
    Word(String),                    // "ls", "-la"
    Pipe,                            // |
    Redirect(RedirectType),          // >, >>, <, 2>
    Background,                      // &
    Semicolon,                       // ;
    Eof,                             // Fin du flux
}
```

**Points clés**:
- Gère les guillemets simples et doubles
- Support de l'échappement avec backslash
- Ignores les espaces blancs
- Reconnaît les opérateurs spéciaux

**Flux**:
1. Initialiser un Lexer avec la chaîne d'entrée
2. Appeler `next_token()` répétitivement
3. Arrêter à `Token::Eof`

**Exemple**:
```rust
let mut lexer = Lexer::new("echo hello | cat");
let tokens = lexer.tokenize();
// Output: [Word("echo"), Word("hello"), Pipe, Word("cat"), Eof]
```

### 2. **parser.rs** - Parsing d'AST

**Responsabilité**: Construire une représentation structurée des commandes.

```rust
pub struct Pipeline {
    pub commands: Vec<SimpleCommand>,
}

pub struct SimpleCommand {
    pub program: String,
    pub args: Vec<String>,
    pub redirects: Vec<Redirect>,
    pub background: bool,
}

pub struct Redirect {
    pub redirect_type: RedirectType,
    pub target: String,
}
```

**Points clés**:
- Parseur récursif descendant
- Gère les pipes entre commandes
- Associe les redirections aux commandes correctes
- Support du background (`&`)

**Flux**:
1. Créer un Parser avec les tokens
2. Appeler `parse()` pour obtenir un Vec<Pipeline>
3. Chaque Pipeline contient une ou plusieurs SimpleCommand

**Exemple**:
```rust
// Input: "ls -la > output.txt"
// Output:
// Pipeline {
//   commands: [SimpleCommand {
//     program: "ls",
//     args: ["-la"],
//     redirects: [Redirect { Output, "output.txt" }],
//     background: false
//   }]
// }
```

### 3. **executor.rs** - Exécution des commandes

**Responsabilité**: Exécuter les commandes construites par le parser.

**Méthodes principales**:

```rust
pub fn execute_pipeline(&mut self, pipeline: &Pipeline) -> i32
    ├─ execute_simple()   // Une commande
    └─ execute_piped()    // Plusieurs commandes avec pipes

fn resolve_command(&self, program: &str) -> Command
    // Cherche le programme dans PATH ou utilise le chemin absolu

fn apply_redirect(&self, command: Command, redirect: &Redirect) -> Command
    // Applique les redirections (>, <, >>, 2>)
```

**Flux d'exécution d'une commande simple**:
1. Vérifier si c'est une builtin
2. Si c'est une builtin et pas de redirections → exécuter directement
3. Sinon → fork un processus enfant
4. Appliquer les redirections
5. Attendre le processus enfant

**Flux d'exécution avec pipes**:
1. Pour chaque commande sauf la première:
   - Créer un pipe
   - Connecter la sortie précédente à l'entrée
2. Lancer tous les processus
3. Attendre le dernier processus

**Points clés**:
- Les builtins s'exécutent dans le processus parent
- Les commandes externes créent des processus enfants
- Les pipes sont créés avec `Stdio::piped()`
- Fermeture correcte des descripteurs de fichiers

### 4. **builtins.rs** - Commandes intégrées

**Responsabilité**: Implémenter les commandes intégrées.

```rust
pub fn is_builtin(cmd: &str) -> bool
    // Vérifie si c'est une commande intégrée

pub fn execute_builtin(cmd: &str, args: &[String], job_manager: &mut JobManager) -> Option<i32>
    // Exécute le builtin et retourne le code de retour
```

**Builtins implémentés**:
- `cd` - Changer de répertoire
- `pwd` - Afficher le répertoire courant
- `export` - Définir des variables d'environnement
- `echo` - Afficher du texte
- `exit` - Quitter le shell
- `jobs` - Lister les jobs
- `fg` / `bg` - Gestion des jobs

**Modifications du système**:
- `cd` et `export` modifient l'état du processus parent
- Les autres ne font que l'I/O

### 5. **job.rs** - Gestion des jobs

**Responsabilité**: Maintenir la table des processus en arrière-plan.

```rust
pub struct Job {
    pub id: usize,          // ID interne du job
    pub pid: u32,           // PID du processus
    pub cmd: String,        // Commande lancée
    pub running: bool,      // État du processus
}

pub struct JobManager {
    jobs: HashMap<usize, Job>,
    next_id: usize,
}
```

**Points clés**:
- Suivi des processus actifs
- Numérotation des jobs (1, 2, 3, ...)
- Envoi de signaux (SIGCONT, SIGSTOP)

### 6. **history.rs** - Historique persistant

**Responsabilité**: Sauvegarder et charger l'historique des commandes.

```rust
pub struct History {
    history_file: PathBuf,      // ~/.rustshell_history
    commands: Vec<String>,      // En mémoire
    position: usize,            // Position actuelle
}
```

**Points clés**:
- Chaque commande est ajoutée à `~/.rustshell_history`
- Chargement au démarrage
- Structure prête pour la navigation (flèches haut/bas)

### 7. **signal.rs** - Gestion des signaux

**Responsabilité**: Gérer les signaux Unix.

```rust
pub struct SignalHandler {
    signals: Signals,
    sigint_received: Arc<Mutex<bool>>,  // Ctrl+C
    sigtstp_received: Arc<Mutex<bool>>, // Ctrl+Z
}
```

**État**: Implémentation préparée pour une utilisation ultérieure.

## Flux de données complet

```
Entrée utilisateur: "ls -la | grep .txt > output.txt"
        ↓
    Lexer::tokenize()
        ↓
    [Word("ls"), Word("-la"), Pipe, Word("grep"), ...]
        ↓
    Parser::parse()
        ↓
    Vec<Pipeline> {
        Pipeline {
            commands: [
                SimpleCommand { program: "ls", args: ["-la"], ... },
                SimpleCommand { program: "grep", args: [".txt"], redirects: [Redirect { Output, "output.txt" }] }
            ]
        }
    }
        ↓
    executor.execute_pipeline()
        ↓
    1. Créer un pipe
    2. Fork + exec ls -la
    3. Fork + exec grep .txt
    4. Rediriger stdout vers output.txt
    5. Attendre les processus
        ↓
    Code de retour: 0 (succès)
        ↓
    history.add("ls -la | grep .txt > output.txt")
        ↓
    Afficher le prompt pour la prochaine commande
```

## Interactions entre modules

### Parser ↔ Executor

Le Parser construit les structures que l'Executor utilise:

```rust
// Parser.rs
pub struct SimpleCommand {
    pub program: String,
    pub args: Vec<String>,
    pub redirects: Vec<Redirect>,
}

// Executor.rs
fn execute_simple(&mut self, cmd: &SimpleCommand) -> i32 {
    // cmd est fourni par le parser
}
```

### Executor ↔ Builtins

L'Executor demande au module builtins d'exécuter les commandes intégrées:

```rust
// executor.rs
if is_builtin(&cmd.program) {
    if let Some(code) = execute_builtin(&cmd.program, &cmd.args, &mut self.job_manager) {
        return code;
    }
}
```

### Executor ↔ JobManager

L'Executor maintient un JobManager pour les processus en arrière-plan:

```rust
// executor.rs
pub struct Executor {
    pub job_manager: JobManager,
}
```

### Main ↔ History

Le main ajoute chaque commande à l'historique:

```rust
// main.rs
history.add(input.to_string());
```

## Gestion des erreurs

### Erreurs du Lexer
- Guillemets non fermées
- Caractères invalides

### Erreurs du Parser
- Commande vide
- Syntaxe invalide (ex: `|` au début)

### Erreurs de l'Executor
- Commande non trouvée
- Permission refusée
- I/O error lors des redirections

Les erreurs sont imprimées sur stderr avec `eprintln!()`.

## Performance

### Optimisations

1. **Builtins rapides**: Les commandes intégrées (cd, pwd, export) s'exécutent directement
2. **Pas de copies inutiles**: Utilisation de références et de moves
3. **PATH cache**: Pourrait être amélioré (actuellement rechercherche à chaque fois)

### Points d'amélioration

1. **Cache du PATH**: Mémoriser les chemins trouvés
2. **Parser incrémental**: Plutôt que tout d'un coup
3. **Lazy evaluation**: Des pipes et redirections

## Extension du projet

### Ajouter un nouveau builtin

1. Ajouter dans `builtins.rs`:
   - Case dans `is_builtin()`
   - Implémentation dans `execute_builtin()`
   - Nouvelle fonction `builtin_xxx()`

2. Exemple:
```rust
"mycommand" => builtin_mycommand(args),

fn builtin_mycommand(args: &[String]) -> Option<i32> {
    println!("My command: {:?}", args);
    Some(0)
}
```

### Ajouter une nouvelle redirection

1. Ajouter dans `lexer.rs`:
   - Nouveau type dans `RedirectType`
   - Reconnaissance dans `next_token()`

2. Ajouter dans `executor.rs`:
   - Cas dans `apply_redirect()`

### Ajouter la substitution de variables

1. Créer un module `expansion.rs`
2. Appeler dans le Parser ou le Lexer
3. Remplacer les `$VAR` par leurs valeurs

### Ajouter le globbing

1. Créer un module `glob.rs`
2. Utiliser la crate `glob`
3. Appeler lors de l'exécution pour développer les patterns

## Testing

Le projet inclut:
- Tests unitaires dans chaque module
- Script de test complet (test.sh)
- Tests manuels possibles

Pour ajouter des tests:
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_something() {
        assert_eq!(1 + 1, 2);
    }
}
```

Exécuter: `cargo test`

---

**Cette architecture permet une extension facile tout en gardant le code simple et modulaire.**
