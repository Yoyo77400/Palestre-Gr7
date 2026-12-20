# D-012 : le cycle d'exécution, une `Machine` qui possède ses tampons et ne restaure pas la mémoire

- **Identifiant** : D-012
- **Date** : 2026-12-20
- **Auteurs** : Yohan
- **Statut** : proposée
- **Commits concernés** : à renseigner au commit de `crates/vm/src/machine.rs`

## 1. Contexte

B.2 fixe les six étapes d'un pas, dans un ordre normatif : `PcOutOfRange`, `BadOpcode`, `Truncated`, prélèvement du
gaz, exécution, avance de `pc`. Le gaz d'une instruction refusée à l'étape 4 n'est pas compté ; celui d'une instruction
exécutée l'est toujours, même si elle faute.

Tout ce dont le cycle a besoin existe : le décodeur (D-006), la table de gaz (D-007), les piles (D-008, D-009), la
trace (D-010) et l'environnement (D-011). Il reste à décider qui tient ces pièces ensemble, et deux points laissés
ouverts :

- D-010 : la trace doit être créée pour un budget au moins égal à celui du tour, et rien ne l'imposait ;
- D-011 : `docs/ARCHITECTURE.md` faisait restaurer la mémoire par la machine après une faute, alors que
  `corpus/FORMAT.md` dit que les écritures antérieures à la faute restent, « la restauration de E.2 n'est pas le fait
  de la machine ».

## 2. Options envisagées

Qui possède les piles, la trace et le budget :

- **Option A** : une structure `Machine` créée par `Machine::new(gas_budget)`, qui possède les deux piles, la trace
  et le budget. `run(&program, &mut memory, &mut env)` exécute un tour. La trace est dimensionnée à la création, pour
  le budget qui servira : on ne peut pas les désaccorder. En contrepartie, le budget est fixé pour la vie de la
  machine : changer de budget demande une autre machine.
- **Option B** : une fonction libre `run_turn(program, memory, budget, env, buffers)`, celle du document
  d'architecture. Le budget peut changer à chaque appel, mais cela fait cinq paramètres, et rien n'empêche de passer
  des tampons prévus pour un budget plus petit.

Qui annule les écritures en mémoire après une faute :

- **Option 1** : personne dans `vm`. La machine laisse la mémoire telle que le tour l'a écrite ; l'arène prend son
  instantané avant d'appeler `run` et le restaure si le tour faute (E.2, étapes 1 et 4).
- **Option 2** : la machine copie les 256 cellules au début du tour et les remet après une faute. L'arène n'a rien à
  faire, mais le `RESULT` de l'exécuteur serait faux : il doit rendre la mémoire avec les écritures d'avant la faute.

## 3. Ce que l'assistant IA a proposé

Le 2026-12-20, l'assistant (Claude) a présenté les options A et 1 à Yohan avant d'écrire, en signalant qu'elles
s'écartent du document d'architecture. Yohan a donné son accord, et l'assistant a écrit :

- `crates/vm/src/machine.rs` : `Machine`, `Outcome { gas_used, fault }`, `run` (le cycle) et `execute` (l'étape 5),
  qui rend `Flow::Next` ou `Flow::Halt` ;
- `impl From<DecodeError> for Fault` dans `crates/vm/src/fault.rs`, annoncée par D-003.

Le prélèvement du gaz tient en une expression, `gas_left.checked_sub(cost)` : `None` veut dire « pas assez », donc
`OutOfGas`, et `gas_left` n'a pas été modifié. Le gaz refusé n'est pas compté sans qu'il y ait de cas à prévoir.

Ce qui est à surveiller :

- **Le cycle est écrit, pas les instructions.** `execute` ne connaît que `HALT` et `JUMPDEST`. Les 41 autres tombent
  dans une branche `_` marquée PROVISOIRE qui rend `BadOpcode`, ce qui est faux pour elles. Tant qu'elle existe, la
  machine ne passe aucun cas du corpus, et le compilateur ne signale pas une instruction oubliée. Elle doit avoir
  disparu à la fin de la phase B.
- Les paramètres `_memory` et `_env` de `run` ne servent pas encore. La signature est celle de la fin ; le tiret bas
  partira avec les blocs qui les utilisent.
- `Outcome` ne porte ni l'action tentée ni la trace : elles arriveront avec `ACT` et `TRACE`.
- `Machine::new` accepte un budget de 0, que la spécification exclut (`1..=65535`). La machine reste correcte (seul
  `HALT` s'exécute), mais le contrôle est à faire là où le budget entre : K.8 prévoit l'erreur `bad_budget`.
- `run` rend toujours `Ok` pour l'instant : `Unavailable` ne peut venir que de `SENSE`, `ACT` et `RAND`.

Vérifications faites (Rust 1.98.1) :

- `cargo fmt --check` et clippy avec `-D warnings` sur tout le workspace passent ;
- 58 tests passent, dont sept pour le cycle : `HALT` gratuit, avance de `pc`, les trois fautes de décodage avec leur
  gaz, l'instruction refusée non comptée, le reliquat exactement nul, `HALT` accepté sans gaz, et deux tours de
  suite identiques ;
- **non vérifié** : aucun cas du corpus. Aucun ne se joue avec `HALT` et `JUMPDEST` seuls.

## 4. Ce que nous avons décidé, et pourquoi

Orientation : options A et 1, à valider en équipe.

- Avec A, la règle « aucune allocation pendant le tour » ne dépend plus de l'attention de l'appelant : la seule
  allocation est dans `Machine::new`.
- `run` prend trois paramètres qui disent chacun une chose : quoi exécuter, sur quelle mémoire, face à quel monde.
- Avec 1, la machine fait exactement ce que K.1 appelle la fonction d'exécution, et le même code sert l'exécuteur et
  l'arène. L'instantané est une règle du jeu (annexe E), il va avec le jeu.
- La mémoire prêtée par `&mut` rend la chose visible à l'appel : la machine écrit dedans, l'appelant en reste
  propriétaire et décide quoi en faire après une faute.

## 5. Ce qui nous ferait changer d'avis

- L'exécuteur doit servir des `EXEC` de budgets différents sur une même session, et créer une `Machine` par `EXEC`
  se révèle coûteux ou gênant : le budget passerait en paramètre de `run`, avec une trace réservée pour 65 535.
- L'arène se retrouve à dupliquer la logique d'instantané à plusieurs endroits.
- La branche provisoire est encore là quand le banc de conformité arrive.
