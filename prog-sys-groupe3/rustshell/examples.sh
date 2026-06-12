#!/bin/bash

# Exemples d'utilisation avancés de RustShell
# Cet script peut être utilisé comme base pour des démonstrations interactives

SHELL="./target/debug/rustshell"

echo "=========================================="
echo "Exemples d'utilisation avancée RustShell"
echo "=========================================="
echo ""

# Exemple 1: Traitement de données
echo "EXEMPLE 1: Traitement de données avec pipes et redirections"
echo "---------------------------------------------------------"
cat > /tmp/numbers.txt << 'EOF'
3
1
4
1
5
9
2
6
EOF

# Créer un pipeline dans RustShell
cat << EOF | $SHELL > /dev/null 2>&1
cat /tmp/numbers.txt | sort | uniq > /tmp/sorted_unique.txt
cat /tmp/sorted_unique.txt
EOF

echo "Fichier trié et dédupliqué créé dans /tmp/sorted_unique.txt"
echo ""

# Exemple 2: Gestion de répertoires
echo "EXEMPLE 2: Navigation et exploration de répertoires"
echo "---------------------------------------------------"
cat << 'EOF' | $SHELL > /tmp/example2.txt 2>&1
pwd
cd /tmp
pwd
ls -la | grep -E "^d"
cd -
pwd
EOF

echo "Navigation effectuée (voir /tmp/example2.txt)"
echo ""

# Exemple 3: Création et manipulation de fichiers
echo "EXEMPLE 3: Création et manipulation de fichiers"
echo "----------------------------------------------"
cat << 'EOF' | $SHELL > /dev/null 2>&1
echo "Line 1 of data" > /tmp/mydata.txt
echo "Line 2 of data" >> /tmp/mydata.txt
echo "Line 3 of data" >> /tmp/mydata.txt
echo "Contenu du fichier:"
cat /tmp/mydata.txt
echo "Nombre de lignes:"
cat /tmp/mydata.txt | wc -l
EOF

echo "Fichier créé et traité avec succès"
echo ""

# Exemple 4: Recherche de texte
echo "EXEMPLE 4: Recherche de texte avec pipes"
echo "---------------------------------------"
cat > /tmp/logfile.txt << 'EOF'
INFO: Starting application
DEBUG: Loading configuration
ERROR: Failed to load config
INFO: Retrying with defaults
ERROR: Network connection failed
WARNING: Running in safe mode
INFO: Application ready
EOF

cat << 'EOF' | $SHELL > /tmp/example4_errors.txt 2>&1
cat /tmp/logfile.txt | grep ERROR
EOF

echo "Erreurs extraites du fichier log:"
cat /tmp/example4_errors.txt
echo ""

# Exemple 5: Différences multiples pipes
echo "EXEMPLE 5: Pipelines complexes"
echo "------------------------------"
cat << 'EOF' | $SHELL > /tmp/example5.txt 2>&1
echo "RECHERCHE DE FICHIERS:"
ls -la /tmp | grep tmp | head -5
echo ""
echo "COMPTAGE:"
ls -la | wc -l
EOF

echo "Résultats sauvegardés dans /tmp/example5.txt"
echo ""

# Exemple 6: Gestion d'erreurs et redirections d'erreurs
echo "EXEMPLE 6: Gestion des erreurs"
echo "-----------------------------"
cat << 'EOF' | $SHELL > /tmp/example6_out.txt 2> /tmp/example6_err.txt
ls /tmp/nonexistent_directory 2> /tmp/example6_err.txt
echo "Commande précédente aurait échoué"
ls /tmp > /tmp/example6_out.txt
echo "Liste de /tmp sauvegardée"
EOF

if [ -s /tmp/example6_err.txt ]; then
    echo "Erreurs capturées avec succès:"
    head -3 /tmp/example6_err.txt
fi
echo ""

# Exemple 7: Environnement
echo "EXEMPLE 7: Gestion de l'environnement"
echo "-----------------------------------"
cat << 'EOF' | $SHELL > /tmp/example7.txt 2>&1
export MY_APP_VERSION=1.0.0
export MY_APP_ENV=production
echo "Variables définie"
export
EOF

echo "Exemple 7 exécuté - variables d'environnement définies"
echo ""

# Exemple 8: Utilisation pratique - Log rotation
echo "EXEMPLE 8: Cas pratique - Gestion de logs"
echo "---------------------------------------"
cat > /tmp/app.log << 'EOF'
2024-05-19 10:00:00 INFO Server started
2024-05-19 10:05:00 DEBUG Processing request
2024-05-19 10:10:00 ERROR Database connection failed
2024-05-19 10:15:00 INFO Retrying connection
2024-05-19 10:20:00 INFO Server ready
2024-05-19 10:25:00 DEBUG Cache hit
2024-05-19 10:30:00 ERROR File not found
EOF

cat << 'EOF' | $SHELL > /dev/null 2>&1
echo "Total log entries:"
cat /tmp/app.log | wc -l
echo ""
echo "Erreurs seulement:"
cat /tmp/app.log | grep ERROR
echo ""
echo "Entrées INFO et DEBUG:"
cat /tmp/app.log | grep -E "INFO|DEBUG"
echo ""
echo "Sauvegarde des erreurs:"
cat /tmp/app.log | grep ERROR > /tmp/errors.log
echo "Erreurs sauvegardées dans /tmp/errors.log"
EOF

echo "Logs traités avec succès"
echo ""

# Exemple 9: Historique
echo "EXEMPLE 9: Utilisation de l'historique"
echo "------------------------------------"
cat << 'EOF' | $SHELL > /dev/null 2>&1
echo "Ces commandes seront enregistrées dans l'historique"
pwd
ls
cd /tmp
pwd
history
EOF

echo "Historique consulté"
echo "Vérifiez ~/.rustshell_history pour voir l'historique persistant"
echo ""

# Exemple 10: Performance comparative
echo "EXEMPLE 10: Performance des pipes"
echo "--------------------------------"

# Créer un fichier de test avec beaucoup de données
seq 1 1000 > /tmp/largefile.txt

echo "Exécution d'une pipeline sur 1000 lignes..."
START=$(date +%s%N)
cat << 'EOF' | $SHELL > /tmp/example10_result.txt 2>&1
cat /tmp/largefile.txt | grep -E "^[2-9]$|^[1-9][0-9]$" | wc -l
EOF
END=$(date +%s%N)
TIME=$((($END - $START) / 1000000))

echo "Pipeline exécutée en ${TIME}ms"
echo "Résultat: $(cat /tmp/example10_result.txt)"
echo ""

# Exemple 11: Commandes builtins
echo "EXEMPLE 11: Démonstration des builtins"
echo "------------------------------------"
cat << 'EOF' | $SHELL > /tmp/example11.txt 2>&1
echo "1. cd et pwd:"
pwd
cd /tmp
pwd
echo ""
echo "2. echo:"
echo "Hello from RustShell!"
echo ""
echo "3. export:"
export TEST_VALUE="success"
export
echo ""
echo "4. jobs (vide si aucun background process):"
jobs
EOF

echo "Démonstration des builtins exécutée"
echo ""

# Nettoyage
echo "=========================================="
echo "Exemples terminés!"
echo "=========================================="
echo ""
echo "Fichiers créés pour examen:"
ls -lh /tmp/example*.txt /tmp/*data.txt /tmp/app.log 2>/dev/null | head -10
echo ""
echo "Historique sauvegardé dans ~/.rustshell_history"

# Nettoyage optionnel (commenté pour conservation)
# rm -f /tmp/example*.txt /tmp/numbers.txt /tmp/*data.txt /tmp/logfile.txt /tmp/app.log /tmp/largefile.txt
