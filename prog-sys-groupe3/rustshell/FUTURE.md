# RustShell - Améliorations futures et roadmap

Ce document guide les améliorations futures du projet.

## 🎯 Vision générale

RustShell est un shell fonctionnel minimal. Les améliorations sont organisées par priorité et complexité.

## Phase 1: Court terme (1-2 jours)

### 🔵 [FACILE] Expansion de variables d'environnement

**Objectif**: Supporter `$HOME`, `$USER`, etc.

**Fichiers à modifier**: `lexer.rs`, `parser.rs`

**Implémentation**:
```rust
// Dans parser.rs, quand on rencontre un Word contenant $
fn expand_variables(word: &str) -> String {
    // Chercher $VAR et remplacer par env::var("VAR")
}
```

**Test**:
```bash
rustshell:1 $ export HOME=/home/test
rustshell:2 $ echo $HOME
/home/test
```

### 🔵 [FACILE] Opérateurs logiques && et ||

**Objectif**: Supporter les opérateurs logiques

**Fichiers à modifier**: `lexer.rs`, `parser.rs`, `executor.rs`

**Implémentation**:
1. Ajouter `Token::And` et `Token::Or` au lexer
2. Modifier le parser pour reconnaître les chaînes de pipelines
3. Dans executor, ne lancer le prochain que si code de retour correct

**Test**:
```bash
rustshell:1 $ echo ok && echo success
rustshell:2 $ false || echo fallback
```

### 🔵 [FACILE] Historique interactif avec flèches

**Objectif**: Navigation avec flèches haut/bas dans l'historique

**Fichiers à modifier**: `main.rs`, `history.rs`

**Dépendance**: Utiliser `termios` (déjà dans Cargo.toml)

**Implémentation**:
```rust
// Dans main.rs, au lieu de read_line
let command = read_line_with_history(&mut history, &mut termios_state)?;
```

### 🟡 [MODÉRÉ] Globbing simple (*.txt, [a-z])

**Objectif**: Expansion de wildcards

**Fichiers à créer**: `glob.rs`

**Implémentation**:
1. Créer un module `glob.rs`
2. Implémenter la correspondance de patterns simples
3. Appeler lors de l'exécution pour développer les arguments

```rust
mod glob;
use glob::expand_glob;

// Dans executor.rs
let expanded_args: Vec<String> = cmd.args.iter()
    .flat_map(|arg| expand_glob(arg))
    .collect();
```

---

## Phase 2: Moyen terme (1 semaine)

### 🟡 [MODÉRÉ] Autocomplétion de fichiers

**Objectif**: Tab pour compléter les noms de fichiers

**Fichiers à créer**: `completion.rs`

**Implémentation**:
```rust
// Lors de la lecture, capturer Tab et proposer les complétions
match key {
    Key::Tab => {
        let completions = find_files_starting_with(&input[last_word..]);
        show_completions(completions);
    }
}
```

### 🟡 [MODÉRÉ] Fonctions de shell

**Objectif**: Permettre de définir des fonctions

**Syntaxe**:
```bash
my_func() {
  echo "Inside my_func"
  pwd
}

my_func
```

**Implémentation**:
1. Ajouter une HashMap<String, Vec<Pipeline>> dans Executor
2. Modifier le parser pour reconnaître `func_name() { ... }`
3. Lors de l'exécution, chercher dans la HashMap

### 🟡 [MODÉRÉ] Alias

**Objectif**: Permettre de créer des raccourcis de commandes

**Syntaxe**:
```bash
alias ll='ls -la'
ll
```

**Implémentation**:
```rust
// Dans Executor
let aliases: HashMap<String, String>;

// Lors de l'exécution
if let Some(expanded) = aliases.get(&cmd.program) {
    // Parser et exécuter `expanded` avec les arguments originaux
}
```

### 🟡 [MODÉRÉ] Substitution de commandes

**Objectif**: Supporter `$(...)` ou `` `...` ``

**Syntaxe**:
```bash
echo "Current dir: $(pwd)"
echo `date`
```

**Implémentation**:
1. Lors du parsing, détecter les substitutions
2. Exécuter la commande imbriquée
3. Remplacer par sa sortie

---

## Phase 3: Long terme (2-3 semaines)

### 🔴 [COMPLEXE] Boucles et conditions

**Objectif**: Supporter `if`, `for`, `while`

**Syntaxe**:
```bash
for file in *.txt; do
  echo "$file"
done

if [ -f file.txt ]; then
  cat file.txt
fi
```

**Implémentation**: Nécessite un vrai parser de script shell

### 🔴 [COMPLEXE] Mode raw du terminal

**Objectif**: Mode raw pour une vraie expérience shell

**Implémentation**: Utiliser `termios` pour gérer le terminal

### 🔴 [COMPLEXE] Readline-like editor

**Objectif**: Éditeur de ligne complet comme bash

**Dépendance**: Utiliser la crate `rustyline`

---

## 📋 Checklist pour chaque implémentation

Pour chaque nouvelle fonctionnalité:

- [ ] Créer un test unitaire
- [ ] Implémenter la logique
- [ ] Ajouter un test d'intégration
- [ ] Documenter dans GUIDE.md
- [ ] Documenter dans ARCHITECTURE.md
- [ ] Mettre à jour STATUS.md

## 🔄 Cycle de développement recommandé

1. **Branche feature**: `git checkout -b feature/nom`
2. **Implémenter**: Faire les changements
3. **Tester**: `cargo test && bash test.sh`
4. **Documenter**: Mettre à jour les docs
5. **Commit**: `git commit -m "feat: description"`

## 📊 Complexité estimée

```
[FACILE - 2h chacune]
├─ Expansion variables: ⭐
├─ Opérateurs logiques: ⭐
└─ Historique interactif: ⭐

[MODÉRÉ - 4h chacune]
├─ Globbing: ⭐⭐
├─ Autocomplétion: ⭐⭐
├─ Fonctions: ⭐⭐
└─ Alias: ⭐⭐

[COMPLEXE - 8h+ chacune]
├─ Boucles/Conditions: ⭐⭐⭐
├─ Mode raw terminal: ⭐⭐⭐
└─ Readline complet: ⭐⭐⭐
```

## 🎓 Ressources pour les implémentations

### Pour Expansion variables
- Documentation: [env variables](https://docs.rs/std/env/)
- Exemple: Parser simple avec regex

### Pour Globbing
- Crate: `glob` ou `globset`
- Pattern matching: `fnmatch` algorithm

### Pour Historique interactif
- Crate: `termios` (déjà présent)
- Tutorial: [Raw mode](https://www.gnu.org/software/bash/manual/html_node/The-Set-Builtin.html)

### Pour Fonctions
- Parsing: Parser recursive descent amélioré
- Stockage: HashMap ou AST augmenté

### Pour Mode raw
- Library: `termios` ou `crossterm`
- Gestion: Save state → raw mode → restore state

---

## 💡 Conseils d'implémentation

1. **Commencer par les tests**:
   - Écrire le test d'abord
   - Puis implémenter pour passer le test

2. **Tester incrementalement**:
   - Après chaque changement, exécuter `cargo test`
   - Avant de continuer à la prochaine fonctionnalité

3. **Garder le code modulaire**:
   - Chaque nouveau module dans son propre fichier
   - Limiter les dépendances entre modules

4. **Documentation en premier**:
   - Documenter les API avant de les implémenter
   - Aide à clarifier le design

5. **Refactoring progressif**:
   - Ne pas tout refactoriser à la fois
   - Après chaque fonctionnalité, améliorer le code existant

---

## 🚀 Priorisation recommandée

### Semaine 1
1. Expansion de variables (court terme)
2. Opérateurs logiques (court terme)
3. Historique interactif (court terme)

### Semaine 2-3
4. Globbing (moyen terme)
5. Autocomplétion (moyen terme)
6. Alias (moyen terme)

### Mois 2
7. Fonctions (moyen terme)
8. Boucles et conditions (long terme)

---

## 📝 Notes de maintenance

- Garder les tests à jour avec chaque changement
- Exécuter `cargo clippy` régulièrement
- Utiliser `cargo fmt` pour le formatage
- Mettre à jour ARCHITECTURE.md si structure change

---

**Bon développement!** 🚀
