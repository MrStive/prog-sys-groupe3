# RustShell - Un Shell POSIX Minimaliste en Rust

## Vue d'ensemble

**RustShell** est un shell interactif minimaliste écrit en Rust qui implémente les fonctionnalités essentielles d'un shell POSIX. C'est un projet éducatif qui démontre comment fonctionnent les shells système et comment le système d'exploitation exécute les commandes.

## Fonctionnalités implémentées

### ✅ Partie 1 - Lexer et Parser de Commandes
- **Tokenisation complète** : reconnaissance des mots, opérateurs (`|`, `>`, `<`, `>>`, `&`)
- **Gestion des quotes** : support des guillemets simples et doubles
- **Échappement de caractères** : support des backslash
- **Construction d'AST** : représentation structurée des commandes (Vec<Command>)

### ✅ Partie 2 - Exécuteur de Commandes Simples
- **Résolution du PATH** : recherche des exécutables dans `$PATH`
- **Exécution via fork/exec** : utilisation de `std::process::Command`
- **Gestion des codes de retour** : propagation des exit codes
- **Commandes builtins** :
  - `cd` - changer de répertoire
  - `pwd` - afficher le répertoire courant
  - `export` - définir des variables d'environnement
  - `echo` - afficher du texte
  - `exit` - quitter le shell
  - `jobs` - lister les jobs actifs
  - `fg` / `bg` - gestion des processus

### ✅ Partie 3 - Pipes et Redirections
- **Pipes Unix** : chaînage de commandes avec `|`
- **Redirections de flux** :
  - `>` - redirection standard output
  - `>>` - ajout à la fin
  - `<` - redirection standard input
  - `2>` - redirection standard error
- **Orchestration de processus** : gestion correcte des descripteurs de fichiers

### ✅ Partie 4 - Gestion des Jobs et Signaux
- **Processus en arrière-plan** : support du `&`
- **Table des jobs** : suivi des processus actifs
- **Signaux** : infrastructure pour Ctrl+C et Ctrl+Z (préparée)

### ✅ Partie 5 - Historique Persistant
- **Sauvegarde** : historique dans `~/.rustshell_history`
- **Navigation** : structure prête pour les touches fléchées
- **Autocomplétion** : infrastructure pour la complétion de noms de fichiers

## Structure du projet

```
rustshell/
├── Cargo.toml           # Dépendances Rust
├── src/
│   ├── main.rs         # Boucle REPL principale
│   ├── lexer.rs        # Tokenisation
│   ├── parser.rs       # Parsing d'AST
│   ├── executor.rs     # Exécution des commandes
│   ├── builtins.rs     # Commandes intégrées
│   ├── job.rs          # Gestion des jobs
│   ├── history.rs      # Historique persistant
│   └── signal.rs       # Gestion des signaux (préparée)
└── target/
    ├── debug/rustshell    # Version debug
    └── release/rustshell  # Version optimisée
```

## Installation et utilisation

### Compilation

```bash
cd rustshell
cargo build              # Debug
cargo build --release   # Optimisé
```

### Exécution

```bash
# Version debug
./target/debug/rustshell

# Version release
./target/release/rustshell
```

### Exemples de commandes

```bash
# Commandes simples
rustshell:1 $ ls -la
rustshell:2 $ pwd
rustshell:3 $ echo hello world

# Pipes
rustshell:4 $ echo test | cat
rustshell:5 $ ls -la | grep .txt

# Redirections
rustshell:6 $ echo hello > output.txt
rustshell:7 $ cat < input.txt > output.txt
rustshell:8 $ ls >> logfile.txt

# Builtins
rustshell:9 $ cd /tmp
rustshell:10 $ export MYVAR=value
rustshell:11 $ jobs
rustshell:12 $ exit

# Historique
rustshell:13 $ history
```

## Tests effectués

### Tests des parties principales

✅ **Lexer & Parser**
```
- Tokenisation simple ✓
- Pipes et redirections ✓
- Guillemets et échappement ✓
```

✅ **Exécuteur simple**
```
- Commandes externes ✓
- Builtins (cd, pwd, export, echo) ✓
- Codes de retour ✓
```

✅ **Pipes et redirections**
```
- Pipes simples: echo test | cat ✓
- Redirections: echo hello > file.txt ✓
- Append: echo world >> file.txt ✓
```

✅ **Historique**
```
- Sauvegarde dans ~/.rustshell_history ✓
- Lecture au démarrage ✓
```

## Dépendances

```toml
[dependencies]
libc = "0.2"                    # Appels système Unix
signal-hook = "0.3"            # Gestion des signaux
signal-hook-registry = "1.4"   # Registre des signaux
nix = "0.27"                   # Wrappers Rust pour POSIX
termios = "0.3"                # Contrôle du terminal
```

## Architecture

### Flux d'exécution

1. **Lecture**: `main.rs` lit l'entrée utilisateur
2. **Lexing**: `lexer.rs` tokenise la ligne de commande
3. **Parsing**: `parser.rs` construit l'AST
4. **Exécution**: `executor.rs` exécute les commandes
5. **Historique**: `history.rs` enregistre la commande

### Gestion des commandes

- **Builtins**: exécutés directement dans le processus parent
- **Externes**: fork + exec dans un processus enfant
- **Pipes**: création de processus enfants chaînés avec pipes Unix
- **Redirections**: appliquées via les descripteurs de fichiers

## Améliorations futures possibles

- [ ] Navigation complète de l'historique (flèches haut/bas)
- [ ] Autocomplétion interactive des fichiers
- [ ] Gestion complète de Ctrl+C et Ctrl+Z
- [ ] Variables de shell locales
- [ ] Fonctions de shell
- [ ] Alias
- [ ] Globbing (`*.txt`, `?`)
- [ ] Substitution de commandes (`` `...` `` ou `$(...)`)
- [ ] Opérateurs logiques (`&&`, `||`)
- [ ] Groupement de commandes (`{ ... }`, `( ... )`)

## Points clés du projet

### Apprentissages système

Ce projet démontre :
1. Comment les shells tokenisent et parsent les lignes de commande
2. Comment les processus sont créés avec fork/exec
3. Comment les pipes Unix connectent les processus
4. Comment les redirections modifient les descripteurs de fichiers
5. Comment l'historique persistant fonctionne
6. Comment les signaux sont gérés en Unix

### Code propre et modulaire

- Chaque partie (lexer, parser, executor, etc.) est isolée
- Les dépendances entre modules sont claires
- Prêt pour être étendu progressivement

## Compilation et tests

```bash
# Compiler
cargo build
cargo build --release

# Vérifier la syntaxe
cargo check

# Exécuter les tests
cargo test

# Nettoyer
cargo clean
```

## License

Libre de modification et d'utilisation à des fins éducatives.

---

**RustShell** - Comprendre Unix en implémentant un shell.
