.PHONY: help build release run test clean clippy fmt doc install

# Couleurs pour l'affichage
BLUE = \033[0;34m
GREEN = \033[0;32m
YELLOW = \033[0;33m
NC = \033[0m # No Color

SHELL_BIN = target/debug/rustshell
SHELL_BIN_RELEASE = target/release/rustshell

help:
	@echo "$(BLUE)╔════════════════════════════════════════╗$(NC)"
	@echo "$(BLUE)║        RustShell - Makefile            ║$(NC)"
	@echo "$(BLUE)╚════════════════════════════════════════╝$(NC)"
	@echo ""
	@echo "$(GREEN)Commandes disponibles:$(NC)"
	@echo ""
	@echo "  $(YELLOW)make build$(NC)       - Compiler la version debug"
	@echo "  $(YELLOW)make release$(NC)     - Compiler la version optimisée"
	@echo "  $(YELLOW)make run$(NC)         - Lancer le shell"
	@echo "  $(YELLOW)make run-release$(NC) - Lancer la version optimisée"
	@echo "  $(YELLOW)make test$(NC)        - Exécuter les tests"
	@echo "  $(YELLOW)make quick-test$(NC)  - Tests rapides d'intégration"
	@echo "  $(YELLOW)make examples$(NC)    - Afficher les exemples avancés"
	@echo "  $(YELLOW)make bench$(NC)       - Benchmark du shell"
	@echo "  $(YELLOW)make clean$(NC)       - Nettoyer les fichiers compilés"
	@echo "  $(YELLOW)make clippy$(NC)      - Vérifier le code avec clippy"
	@echo "  $(YELLOW)make fmt$(NC)         - Formater le code"
	@echo "  $(YELLOW)make doc$(NC)         - Générer la documentation"
	@echo "  $(YELLOW)make check$(NC)       - Vérifier la syntaxe sans compiler"
	@echo ""
	@echo "$(GREEN)Exemples:$(NC)"
	@echo ""
	@echo "  make build && make run       - Compiler et lancer"
	@echo "  make release && make test    - Compiler et tester la version optimisée"
	@echo ""

build: check
	@echo "$(GREEN)Compilation de la version debug...$(NC)"
	cargo build

release: check
	@echo "$(GREEN)Compilation de la version optimisée...$(NC)"
	cargo build --release

run: build
	@echo "$(GREEN)Lancement du shell...$(NC)"
	@echo ""
	$(SHELL_BIN)

run-release: release
	@echo "$(GREEN)Lancement du shell (version optimisée)...$(NC)"
	@echo ""
	$(SHELL_BIN_RELEASE)

test: build
	@echo "$(GREEN)Exécution des tests unitaires...$(NC)"
	@cargo test
	@echo ""
	@echo "$(GREEN)Exécution des tests d'intégration...$(NC)"
	@bash test.sh

quick-test: build
	@echo "$(GREEN)Tests rapides...$(NC)"
	@bash test.sh | tail -15

examples: build
	@echo "$(GREEN)Exécution des exemples...$(NC)"
	@bash examples.sh

bench: release
	@echo "$(GREEN)Benchmark - Pipeline sur 1000 lignes...$(NC)"
	@seq 1 1000 > /tmp/benchmark.txt
	@time $(SHELL_BIN_RELEASE) << EOF > /dev/null 2>&1
	@cat /tmp/benchmark.txt | grep -E "^[2-9]$$|^[1-9][0-9]$$" | wc -l
	@exit
	@EOF
	@rm /tmp/benchmark.txt

clean:
	@echo "$(YELLOW)Nettoyage des fichiers compilés...$(NC)"
	cargo clean
	@echo "$(GREEN)Nettoyage terminé.$(NC)"

clippy:
	@echo "$(YELLOW)Vérification avec clippy...$(NC)"
	cargo clippy -- -D warnings

fmt:
	@echo "$(YELLOW)Formatage du code...$(NC)"
	cargo fmt

fmt-check:
	@echo "$(YELLOW)Vérification du formatage...$(NC)"
	cargo fmt -- --check

doc:
	@echo "$(YELLOW)Génération de la documentation...$(NC)"
	cargo doc --no-deps --open

check:
	@echo "$(YELLOW)Vérification de la syntaxe...$(NC)"
	cargo check

all: clean build release test
	@echo "$(GREEN)Compilation et tests complètes réussis!$(NC)"

info:
	@echo "$(BLUE)Informations du projet:$(NC)"
	@echo ""
	@echo "  Nom: RustShell"
	@echo "  Version: 0.1.0"
	@echo "  Language: Rust"
	@echo "  Edition: 2021"
	@echo ""
	@echo "$(BLUE)Fichiers:$(NC)"
	@wc -l src/*.rs | tail -1
	@echo ""
	@echo "$(BLUE)Modules:$(NC)"
	@ls -1 src/*.rs | wc -l
	@echo ""

lines:
	@echo "$(BLUE)Comptage des lignes:$(NC)"
	@echo ""
	@echo "  Source code:"
	@wc -l src/*.rs
	@echo ""
	@echo "  Total Rust:"
	@find . -name "*.rs" -type f | xargs wc -l | tail -1
	@echo ""
	@echo "  Documentation:"
	@wc -l *.md
	@echo ""

.DEFAULT_GOAL := help
