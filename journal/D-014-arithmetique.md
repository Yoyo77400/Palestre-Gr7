# D-014 : l'arithmétique, enveloppante partout, et la division sans `wrapping_div`

- **Identifiant** : D-014
- **Date** : 2026-12-21
- **Auteurs** : Fouad
- **Statut** : proposée
- **Commits concernés** : à renseigner au commit de `crates/vm/src/machine.rs` et `crates/vm/tests/corpus.rs`

## 1. Contexte

Six instructions de B.3 calculent : `ADD`, `SUB`, `MUL`, `DIV`, `MOD` et `NEG`. La spécification pose trois règles :

- toute l'arithmétique est enveloppante, un dépassement n'est jamais une faute ;
- `DIV` et `MOD` par zéro lèvent `DivByZero` ;
- `i64::MIN / -1` vaut `i64::MIN` et `i64::MIN % -1` vaut `0`.

Le cycle (D-012) et la pile (D-008, D-013) existent déjà : il ne reste qu'à écrire six branches dans `execute`.

## 2. Options envisagées

Pour `ADD`, `SUB`, `MUL` et `NEG`, pas de choix : `wrapping_add`, `wrapping_sub`, `wrapping_mul`, `wrapping_neg`.

Pour `DIV` et `MOD`, une fois le zéro écarté par un `if` :

- **Option A** : `a.wrapping_div(b)` et `a.wrapping_rem(b)`. C'est le nom qui dit « enveloppant ». Mais ces deux
  fonctions paniquent si `b` vaut zéro, et clippy (`arithmetic_side_effects`, refusé par notre CI) ne voit pas le
  `if` au-dessus : il refuse la ligne.
- **Option B** : `a.checked_div(b).unwrap_or(i64::MIN)` et `a.checked_rem(b).unwrap_or(0)`. `checked_div` rend `None`
  dans deux cas seulement : diviseur nul, ou `i64::MIN / -1`. Le premier est déjà traité, donc `None` veut dire le
  second, et la valeur de repli est celle de la spécification. Aucune panique possible, même si quelqu'un retire le
  `if` par erreur.
- **Option C** : garder l'option A avec un `#[allow(clippy::arithmetic_side_effects)]`. Écarté : D-002 veut ces
  exceptions rares, et ici une écriture sans panique existe.

Ordre des contrôles : on dépile `b` puis `a` avant de regarder si `b` est nul. Avec un seul `0` sur la pile, la faute
est donc `StackUnderflow`, pas `DivByZero`.

## 3. Ce que l'assistant IA a proposé

Le 2026-12-21, à la demande de Fouad, l'assistant (Claude) a écrit les six branches avec `pop` et `push`, comme
D-013, d'abord avec l'option A. Clippy l'a refusée, et il est passé à l'option B.

Ce qui est à surveiller :

- La valeur de repli de `unwrap_or` n'est juste que parce que le `if b == 0` est au-dessus. Les deux lignes se
  lisent ensemble ; un commentaire le dit dans le code.
- Les cinq résultats ajoutés à `crates/vm/tests/corpus.rs` sont recopiés à la main, comme les onze de D-013.
- La branche provisoire de D-012 couvre encore 26 instructions.

Vérifications faites (Rust 1.98.1) :

- `cargo fmt --check` et clippy avec `-D warnings` sur tout le workspace passent ;
- 77 tests passent, dont sept nouveaux tests unitaires (l'ordre `a` puis `b`, les dépassements, la division tronquée
  vers zéro, le signe du reste, `i64::MIN` divisé par `-1`, la division par zéro et son gaz de 9, la pile trop
  courte) ;
- cinq cas du corpus de plus donnent le `gas_used`, la `fault` et la `trace` attendus : 011, 012, 013, 014 et 202.

## 4. Ce que nous avons décidé, et pourquoi

Orientation : option B, à valider en équipe.

- Elle passe la CI sans exception à la règle clippy.
- Elle ne peut pas paniquer, quelle que soit l'entrée : c'est l'exigence première d'une machine qui exécute du code
  qu'elle n'a pas écrit.
- Le coût est nul : une comparaison de plus, déjà faite par le processeur pour la division.

## 5. Ce qui nous ferait changer d'avis

- Clippy apprend à suivre le `if b == 0` : `wrapping_div` redeviendrait l'écriture la plus lisible.
- Une version de la spécification change la valeur de `i64::MIN / -1` ou en fait une faute.
