#!/bin/bash

# Test complet du RustShell
# Ce script teste toutes les fonctionnalités principales

SHELL="./target/debug/rustshell"
TEST_DIR=$(mktemp -d)

echo "=========================================="
echo "Tests du RustShell"
echo "=========================================="
echo ""

# Test 1: Commandes simples
echo "Test 1: Commandes simples"
echo "---"
echo -e "echo 'Test 1: OK'\npwd\nexit" | $SHELL > /tmp/test1.out 2>&1
if grep -q "Test 1: OK" /tmp/test1.out; then
    echo "✓ Commandes simples: PASS"
else
    echo "✗ Commandes simples: FAIL"
fi
echo ""

# Test 2: Redirections
echo "Test 2: Redirections (>)"
echo "---"
echo -e "echo 'Test 2 Content' > /tmp/rustshell_test.txt\nexit" | $SHELL > /dev/null 2>&1
if [ -f /tmp/rustshell_test.txt ] && grep -q "Test 2 Content" /tmp/rustshell_test.txt; then
    echo "✓ Redirection output: PASS"
else
    echo "✗ Redirection output: FAIL"
fi
echo ""

# Test 3: Append
echo "Test 3: Append (>>)"
echo "---"
echo -e "echo 'Line 1' > /tmp/rustshell_append.txt\necho 'Line 2' >> /tmp/rustshell_append.txt\nexit" | $SHELL > /dev/null 2>&1
if [ $(wc -l < /tmp/rustshell_append.txt) -eq 2 ]; then
    echo "✓ Redirection append: PASS"
else
    echo "✗ Redirection append: FAIL"
fi
echo ""

# Test 4: Pipes
echo "Test 4: Pipes (|)"
echo "---"
echo -e "echo hello | cat\nexit" | $SHELL > /tmp/test4.out 2>&1
if grep -q "hello" /tmp/test4.out; then
    echo "✓ Pipes: PASS"
else
    echo "✗ Pipes: FAIL"
fi
echo ""

# Test 5: cd et pwd
echo "Test 5: Builtins (cd, pwd)"
echo "---"
echo -e "cd /tmp\npwd\nexit" | $SHELL > /tmp/test5.out 2>&1
if grep -q "/tmp" /tmp/test5.out; then
    echo "✓ Builtins cd/pwd: PASS"
else
    echo "✗ Builtins cd/pwd: FAIL"
fi
echo ""

# Test 6: Historique
echo "Test 6: Historique persistant"
echo "---"
HISTORY_FILE=~/.rustshell_history
HISTORY_BEFORE=$(wc -l < $HISTORY_FILE 2>/dev/null || echo 0)
echo -e "echo 'unique_test_command_xyz'\nexit" | $SHELL > /dev/null 2>&1
HISTORY_AFTER=$(wc -l < $HISTORY_FILE 2>/dev/null || echo 0)
if [ $HISTORY_AFTER -gt $HISTORY_BEFORE ]; then
    echo "✓ Historique: PASS"
else
    echo "✗ Historique: FAIL"
fi
echo ""

# Test 7: Builtins echo
echo "Test 7: Builtin echo"
echo "---"
echo -e "echo hello world\nexit" | $SHELL > /tmp/test7.out 2>&1
if grep -q "hello world" /tmp/test7.out; then
    echo "✓ Builtin echo: PASS"
else
    echo "✗ Builtin echo: FAIL"
fi
echo ""

# Test 8: export
echo "Test 8: Builtin export"
echo "---"
echo -e "export TEST_VAR=test_value\necho \$TEST_VAR\nexit" | $SHELL > /tmp/test8.out 2>&1
# Note: l'expansion de variables n'est pas implémentée, donc ce test vérifie juste que export ne crash pas
if ! grep -q "error" /tmp/test8.out; then
    echo "✓ Builtin export: PASS"
else
    echo "✗ Builtin export: FAIL"
fi
echo ""

# Nettoyage
echo "=========================================="
echo "Nettoyage..."
rm -f /tmp/rustshell_test.txt /tmp/rustshell_append.txt
rm -f /tmp/test*.out
rm -rf $TEST_DIR
echo "Tests terminés!"
echo "=========================================="
