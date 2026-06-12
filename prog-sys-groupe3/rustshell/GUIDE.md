# Guide d'utilisation RustShell

## Démarrage rapide

### Installation

```bash
# Cloner/accéder au répertoire du projet
cd rustshell

# Compiler
cargo build

# Lancer le shell
./target/debug/rustshell
```

## Fonctionnalités disponibles

### 1. Commandes simples

Les commandes basiques fonctionnent exactement comme dans bash:

```bash
rustshell:1 $ ls
rustshell:2 $ ls -la
rustshell:3 $ pwd
rustshell:4 $ whoami
rustshell:5 $ date
```

### 2. Redirections

#### Redirection de sortie (>)
Redirige la sortie standard vers un fichier (crée ou écrase):

```bash
rustshell:1 $ echo "Hello" > output.txt
rustshell:2 $ ls -la > file_list.txt
rustshell:3 $ cat file_list.txt
```

#### Append (>>)
Ajoute à la fin d'un fichier:

```bash
rustshell:1 $ echo "Line 1" > myfile.txt
rustshell:2 $ echo "Line 2" >> myfile.txt
rustshell:3 $ echo "Line 3" >> myfile.txt
rustshell:4 $ cat myfile.txt
Line 1
Line 2
Line 3
```

#### Redirection d'entrée (<)
Utilise un fichier comme entrée:

```bash
rustshell:1 $ cat < input.txt
rustshell:2 $ wc < input.txt
```

#### Redirection des erreurs (2>)
Redirige les messages d'erreur:

```bash
rustshell:1 $ ls nonexistent 2> error.log
rustshell:2 $ cat error.log
```

### 3. Pipes (|)

Chaîne les commandes - la sortie de la première devient l'entrée de la seconde:

```bash
# Lister les fichiers avec détails et chercher les fichiers .txt
rustshell:1 $ ls -la | grep .txt

# Compter le nombre de fichiers
rustshell:2 $ ls | wc -l

# Chercher un texte dans plusieurs fichiers
rustshell:3 $ cat *.log | grep error

# Tri et dénomination des doublons
rustshell:4 $ cat file.txt | sort | uniq
```

### 4. Commandes builtins

Les builtins sont des commandes intégrées au shell:

#### cd - Changer de répertoire

```bash
rustshell:1 $ cd /tmp
rustshell:2 $ pwd
/tmp
rustshell:3 $ cd ~
rustshell:4 $ pwd
/home/nourka
```

#### pwd - Afficher le répertoire courant

```bash
rustshell:1 $ pwd
/home/nourka/Documents
```

#### echo - Afficher du texte

```bash
rustshell:1 $ echo Hello World
Hello World

rustshell:2 $ echo "Multiple words"
Multiple words

rustshell:3 $ echo "Line 1" > newfile.txt
```

#### export - Définir des variables d'environnement

```bash
rustshell:1 $ export MYVAR=myvalue
rustshell:2 $ export PATH=/usr/local/bin:$PATH
rustshell:3 $ export  # Affiche toutes les variables
```

#### jobs - Lister les processus en arrière-plan

```bash
rustshell:1 $ sleep 100 &
rustshell:2 $ jobs
[1]  1234  sleep 100
```

#### fg/bg - Amener au premier/arrière-plan

```bash
rustshell:1 $ sleep 100 &
rustshell:2 $ fg %1    # Ramène le job 1 en avant-plan
rustshell:3 $ bg %1    # Envoie le job 1 en arrière-plan
```

#### exit - Quitter le shell

```bash
rustshell:1 $ exit
```

### 5. Historique

L'historique des commandes est sauvegardé automatiquement dans `~/.rustshell_history`:

```bash
rustshell:1 $ history        # Affiche l'historique
   1  ls
   2  pwd
   3  cd /tmp
   4  ls -la
   5  history
```

## Exemples avancés

### Exemple 1: Traitement de fichiers

```bash
# Créer un fichier avec plusieurs lignes
rustshell:1 $ echo "apple" > fruits.txt
rustshell:2 $ echo "banana" >> fruits.txt
rustshell:3 $ echo "cherry" >> fruits.txt

# Chercher les fruits contenant 'a'
rustshell:4 $ cat fruits.txt | grep a
apple
banana

# Compter les lignes
rustshell:5 $ cat fruits.txt | wc -l
3

# Trier les fruits
rustshell:6 $ cat fruits.txt | sort
apple
banana
cherry

# Copier le fichier
rustshell:7 $ cat fruits.txt > fruits_backup.txt
```

### Exemple 2: Navigation et listing

```bash
# Afficher le répertoire courant
rustshell:1 $ pwd

# Aller dans le répertoire home
rustshell:2 $ cd ~

# Lister les fichiers avec détails
rustshell:3 $ ls -la

# Lister seulement les fichiers .txt
rustshell:4 $ ls -la | grep .txt

# Compter les répertoires
rustshell:5 $ ls -ld */ | wc -l
```

### Exemple 3: Gestion de l'environnement

```bash
# Vérifier le répertoire de travail
rustshell:1 $ pwd
/home/nourka

# Définer une variable
rustshell:2 $ export PROJECT=/home/nourka/myproject

# Utiliser la variable (fonctionne dans les commandes)
rustshell:3 $ cd $PROJECT
# (Note: l'expansion de variables n'est pas encore complètement implémentée)
```

### Exemple 4: Création d'un pipeline complexe

```bash
# Créer un fichier de test
rustshell:1 $ echo "Alice 85" > grades.txt
rustshell:2 $ echo "Bob 92" >> grades.txt
rustshell:3 $ echo "Charlie 78" >> grades.txt

# Traiter avec un pipeline
rustshell:4 $ cat grades.txt | grep -v Bob | head -2
Alice 85
Charlie 78

# Sauvegarde dans un fichier
rustshell:5 $ cat grades.txt | grep -v Bob > filtered_grades.txt
```

## Limitations actuelles

Les fonctionnalités suivantes ne sont pas encore implémentées:

- ✗ Expansion des variables (`$VAR`)
- ✗ Expansion des globbing (`*.txt`, `[a-z]`)
- ✗ Substitution de commandes (`` `...` ``, `$(...)`)
- ✗ Navigation interactive de l'historique (flèches haut/bas)
- ✗ Autocomplétion interactif
- ✗ Variables locales de shell
- ✗ Fonctions de shell
- ✗ Alias
- ✗ Opérateurs logiques (`&&`, `||`)
- ✗ Groupement de commandes (`{ ... }`, `( ... )`)

## Comparaison avec bash

| Fonctionnalité | bash | RustShell |
|---|---|---|
| Commandes simples | ✓ | ✓ |
| Pipes | ✓ | ✓ |
| Redirections (>, >>, <) | ✓ | ✓ |
| Redirection erreurs (2>) | ✓ | ✓ |
| cd, pwd | ✓ | ✓ |
| echo | ✓ | ✓ |
| export | ✓ | ✓ |
| jobs, fg, bg | ✓ | ✓ |
| Historique | ✓ | ✓ |
| Variables d'env | ✓ | ◐ |
| Globbing | ✓ | ✗ |
| Boucles | ✓ | ✗ |
| Conditions | ✓ | ✗ |

## Conseils d'utilisation

1. **Pour quitter**, tapez `exit` ou Ctrl+D
2. **L'historique** est automatiquement sauvegardé dans `~/.rustshell_history`
3. **Les builtins** s'exécutent toujours dans le processus parent
4. **Les pipes** créent des processus enfants chaînés
5. **Les redirections** fonctionnent avec tous les types de commandes

## Dépannage

### Le shell n'exécute pas ma commande

Vérifiez que:
1. La commande existe (tapez `which commande`)
2. Le chemin est dans `$PATH`
3. Le fichier exécutable a les permissions appropriées

### Les redirections ne fonctionnent pas

- Vérifiez que vous avez la permission d'écrire dans le répertoire
- Assurez-vous que le fichier n'est pas verrouillé

### L'historique n'est pas sauvegardé

- Vérifiez que `~/.rustshell_history` est accessible en écriture
- Le fichier est créé automatiquement s'il n'existe pas

---

**Pour plus d'informations**, consultez le [README.md](README.md) principal du projet.
