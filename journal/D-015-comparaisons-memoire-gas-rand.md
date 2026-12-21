# D-015 : comparaisons, mémoire, `GAS` et `RAND`, et un type `Interrupt` pour l'environnement muet

- **Identifiant** : D-015
- **Date** : 2026-12-21
- **Auteurs** : Fouad
- **Statut** : proposée
- **Commits concernés** : à renseigner au commit de `crates/vm/src/machine.rs` et `crates/vm/tests/corpus.rs`

## 1. Contexte

Dix instructions de B.3, en trois groupes :

- `EQ`, `LT`, `GT`, `NOT` : elles rendent `0` ou `1`. `LT` et `GT` sont signées, `NOT` est logique (B.6) ;
- `LOAD k`, `STORE k`, `LOADX`, `STOREX` : elles lisent et écrivent la mémoire de D-009 ;
- `GAS` empile le gaz restant, son propre coût déjà payé (B.7) ; `RAND` empile un tirage demandé à l'environnement.

Jusqu'ici `execute` ne recevait ni la mémoire, ni l'environnement, ni le gaz restant, et ne pouvait rendre qu'une
faute. Or `RAND` peut échouer d'une autre façon : l'environnement ne répond pas, et le tour doit être abandonné sans
résultat (K.6, D-011).

## 2. Options envisagées

Comment `execute` dit que l'environnement n'a pas répondu :

- **Option A** : un type privé `Interrupt { Fault(Fault), Unavailable }`, avec `From<Fault>` et `From<Unavailable>`.
  Les `?` déjà écrits continuent de marcher, `env.rand()?` aussi, et `run` sépare les deux cas en un seul `match`.
- **Option B** : `execute` rend `Result<Result<Flow, Fault>, Unavailable>`, la forme de `Environment::sense`. Pas de
  type en plus, mais chaque `?` existant sur une faute devrait être réécrit.
- **Option C** : traiter `RAND` dans `run`, hors de `execute`. `execute` ne change pas, mais le `match` des
  instructions est coupé en deux, et `SENSE` et `ACT` poseront la même question.

Ordre des contrôles :

- `STOREX` dépile l'adresse puis la valeur avant d'écrire : avec une adresse invalide et pas de valeur, la faute est
  `StackUnderflow`. C'est la règle du cas 063 pour `STORE k`, étendue à `STOREX`.
- `RAND` demande son tirage puis empile. Sur une pile pleine, l'environnement est donc interrogé avant la faute
  `StackOverflow`.

## 3. Ce que l'assistant IA a proposé

Le 2026-12-21, à la demande de Fouad, l'assistant (Claude) a écrit l'option A et les dix branches avec `pop` et
`push`, comme D-013. `execute` reçoit maintenant `memory`, `env` et `gas_left`.

Ce qui est à surveiller :

- **`RAND` sur une pile pleine n'est pas tranché par la spécification.** Le transcript des rappels est normatif
  (K.5) : si la machine de référence vérifie la pile avant de demander le tirage, la nôtre émet un `RAND` de trop.
  Aucun cas du corpus ne le couvre. À vérifier avec la machine de référence, et `SENSE` aura la même question.
- `GAS` reçoit `gas_left` après le prélèvement de l'étape 4 : il n'y a rien à soustraire dans la branche. Si
  l'étape 4 est déplacée un jour, `GAS` devient faux de 2.
- Les cas 062 et 204 du corpus ont deux exécutions ; le test ne joue que la première, sur une mémoire à zéro, et ne
  compare toujours pas `mem`. Les tests unitaires relisent la mémoire après le tour.
- 055b et 212 ne sont pas dans le tableau : ils demandent `SENSE` et les sauts.
- La branche provisoire de D-012 couvre encore 16 instructions.

Vérifications faites (Rust 1.98.1) :

- `cargo fmt --check` et clippy avec `-D warnings` sur tout le workspace passent ;
- 92 tests passent, dont quinze nouveaux tests unitaires ;
- cinq cas du corpus de plus donnent le `gas_used`, la `fault` et la `trace` attendus : 055, 062, 063, 203 et 204.

## 4. Ce que nous avons décidé, et pourquoi

Orientation : option A, à valider en équipe.

- Aucune ligne existante de `execute` n'a changé de forme, sauf les deux `return Err(...)`, qui prennent un `.into()`.
- `SENSE` et `ACT` s'écriront de la même façon, sans nouveau mécanisme.
- `Interrupt` reste privé : l'interface publique de `run` n'a pas bougé.

## 5. Ce qui nous ferait changer d'avis

- La machine de référence n'interroge pas l'environnement quand la pile est pleine : il faudrait un contrôle de
  hauteur avant le rappel, donc une méthode de plus dans `DataStack`.
- Une troisième cause d'arrêt apparaît : `Interrupt` gagnerait une variante, ou l'option B redeviendrait plus simple.
