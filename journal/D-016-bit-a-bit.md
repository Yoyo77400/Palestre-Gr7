# D-016 : le bit à bit, et les décalages hors de `0..=63`

- **Identifiant** : D-016
- **Date** : 2026-12-31
- **Auteurs** : Guillaume
- **Statut** : proposée
- **Commits concernés** : à renseigner au commit de `crates/vm/src/machine.rs` et `crates/vm/tests/corpus.rs`

## 1. Contexte

Sept instructions de B.6 : `AND`, `OR`, `XOR`, `BNOT`, `SHL`, `SHR` et `SAR`. Elles servent surtout à lire les masques
des capteurs, où chaque direction occupe un bit.

Les quatre premières se traduisent par un opérateur de Rust. Les décalages posent une question : la spécification
accepte n'importe quel compte `n`, même négatif, sans jamais fauter. En Rust, décaler un `i64` de 64 bits ou plus
panique en debug, ce que l'invariant 5 interdit.

## 2. Options envisagées

- **Option A** : un `match n` avec le cas `0..=63`, qui décale, et le cas `_`, qui rend la valeur de la spécification.
  Le code se lit comme B.6, mais le `match` est répété trois fois.
- **Option B** : convertir `n` en `u32`, puis `checked_shl` et `checked_shr`, qui rendent `None` à partir de 64. La
  borne n'est plus écrite à la main, mais il faut gérer deux échecs : la conversion et le décalage.
- **Option C** : `wrapping_shl` et `wrapping_shr`. Plus court, mais faux : le compte est pris modulo 64, donc décaler de
  64 rendrait `a` au lieu de `0`.

## 3. Ce que l'assistant IA a proposé

L'assistant (Claude) avait d'abord écrit une version complète. Je l'ai mise de côté sans l'appliquer, pour refaire le
travail à la main. Il m'a ensuite guidé étape par étape, sans modifier les fichiers. Il a proposé l'option A, le code
des blocs, les tests et les neuf lignes du corpus. J'ai écrit `OR` et `XOR` à partir du bloc `AND`.


Vérifications faites (Rust 1.98.1) :

- `cargo fmt --check` et clippy avec `-D warnings` sur tout le workspace passent ;
- 98 tests passent, dont six nouveaux tests unitaires ;
- neuf cas du corpus de plus donnent le `gas_used`, la `fault` et la `trace` attendus : 044, 044b, 045, 045b, 049, 049b,
  050, 050b et 211.

La branche provisoire de D-012 couvre encore 9 instructions.

## 4. Ce que nous avons décidé, et pourquoi

Orientation : option A, à valider en équipe.

On vérifie `n` avant de décaler, parce qu'un programme peut envoyer n'importe quelle valeur, et que Rust panique en
debug si on décale de 64 ou plus. Hors de `0..=63`, on rend donc la valeur prévue par la spécification : `0` pour `SHL`
et `SHR`, le signe pour `SAR`. L'option A se relit directement à côté de B.6.


## 5. Ce qui nous ferait changer d'avis

- D'autres instructions ont besoin de la même borne : le `match` répété deviendrait une fonction.
- Un cas caché du corpus donne un autre résultat sur un compte hors de `0..=63`.