# D-017 : les sauts, `Flow::Jump` et une seule vérification de la cible

- **Identifiant** : D-017
- **Date** : 2026-12-31
- **Auteurs** : Guillaume
- **Statut** : proposée
- **Commits concernés** : à renseigner au commit de `crates/vm/src/machine.rs` et `crates/vm/tests/corpus.rs`

## 1. Contexte

`JMP`, `JZ` et `JNZ` changent l'adresse de la prochaine instruction. Jusqu'ici, `execute` ne pouvait répondre que
« continuer » (`Flow::Next`) ou « finir » (`Flow::Halt`), et seul `run` modifiait `pc`.

La cible se compte depuis l'instruction qui suit le saut, et doit être un `JUMPDEST` (B.4). Sinon, c'est `BadJump`.

## 2. Options envisagées

- **Option A** : `execute` rend `Flow::Jump(adresse)`, et `run` change `pc`. `pc` n'est modifié qu'à un seul endroit,
  mais `execute` reçoit un paramètre de plus, `next`, l'adresse de l'instruction suivante.
- **Option B** : donner `&mut pc` à `execute`, et chaque instruction le modifie. Pas de nouvelle variante, mais `run` ne
  sait plus s'il doit encore avancer après l'instruction.

## 3. Ce que l'assistant IA a proposé

L'assistant (Claude) a proposé l'option A, le code de `JMP` et de `JZ`, la fonction `landing`, les tests et les sept
lignes du corpus. J'ai saisi le code, sauf le changement de `pc` dans `run`, qu'il a écrit à ma demande. J'ai écrit
`JNZ` à partir de `JZ`.

Vérifications faites (Rust 1.98.1) :

- `cargo fmt --check` et clippy avec `-D warnings` sur tout le workspace passent ;
- 102 tests passent, dont quatre nouveaux tests unitaires ;
- sept cas du corpus de plus donnent le `gas_used`, la `fault` et la `trace` attendus : 006, 019, 020, 021, 022, 208 et
  212.

La branche provisoire de D-012 couvre encore 6 instructions.

## 4. Ce que nous avons décidé, et pourquoi

Orientation : option A, à valider en équipe.

On vérifie la cible dans une seule fonction, `landing`, parce que sa evite de dupliquer le code de vérification dans chaque instruction.

## 5. Ce qui nous ferait changer d'avis

- `CALL` et `RETURN` ne rentrent pas dans `Flow::Jump` : il faudrait une autre variante.
- `execute` a déjà beaucoup de paramètres : s'il en faut encore un, on les regroupera dans une structure.