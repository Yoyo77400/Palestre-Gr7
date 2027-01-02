# D-020 : `JMPX`, `CALL`, `CALLX` et `RETURN`, avec les outils déjà en place

- **Identifiant** : D-020
- **Date** : 2027-01-02
- **Auteurs** : Ethan
- **Statut** : proposée
- **Commits concernés** : à renseigner au commit de `crates/vm/src/machine.rs` et `crates/vm/tests/corpus.rs`

## 1. Contexte

Il manquait quatre instructions à la machine. Elles tombaient dans la branche provisoire de D-012, qui rendait
`BadOpcode`, et douze cas du corpus officiel échouaient à cause d'elles.

- `JMPX` et `CALLX` dépilent leur cible, qui est une adresse absolue (B.4) ;
- `CALL` et `CALLX` retiennent l'adresse de retour dans la pile d'appels ;
- `RETURN` revient à cette adresse, qui n'a pas besoin d'être un `JUMPDEST`.

## 2. Options envisagées

- **Option A** : réutiliser `Flow::Jump`, `landing` (D-017) et `CallStack` (D-009). `RETURN` rend aussi un
  `Flow::Jump`, mais sans passer par `landing`. Rien de nouveau à expliquer, avec deux lignes répétées entre `JMPX` et
  `CALLX`.
- **Option B** : ajouter `Flow::Call` et `Flow::Return`, et gérer la pile d'appels dans `run`. Les appels seraient
  visibles dans le type, mais `run` ferait une partie du travail de `execute`.

## 3. Ce que l'assistant IA a proposé

L'assistant IA a proposé l'option A.

Ce qui est à surveiller :

- L'ordre compte. `CALLX` dépile sa cible avant de retenir l'adresse de retour : sur une pile vide, la faute est
  `StackUnderflow` (cas 054b).
- L'adresse de retour est retenue avant de vérifier la cible. Avec 16 appels en cours et une mauvaise cible, la faute
  est donc `CallStackOverflow`, pas `BadJump`. C'est l'ordre du texte de B.3, mais aucun cas public ne le teste.
- Les cas 051b et 210 utilisent `SENSE`. Ils ne sont pas dans `tests/corpus.rs`, dont l'environnement ne répond pas.

Vérifications faites (Rust 1.98.1) :

- `cargo fmt --check` et clippy avec `-D warnings` sur tout le workspace passent ;
- 134 tests passent, dont six nouveaux tests unitaires, et dix cas de plus dans `tests/corpus.rs` ;
- avec un outil hors du dépôt, les 62 cas exécutables du corpus donnent les bons rappels, `gas_used`, `fault`, `trace`
  et `mem`. Le champ `act` n'est pas vérifié, la machine ne le rend pas encore ;
- sur 200 000 programmes aléatoires, aucun `panic`. Les seuls résultats qui changent par rapport à l'ancienne version
  sont ceux qui finissaient sur `BadOpcode`.

## 4. Ce que nous avons décidé, et pourquoi

Orientation : option A, à valider en équipe.

- Tout existait déjà, il n'y a ni nouveau type ni nouvelle fonction.
- `pc` n'est toujours modifié qu'à un seul endroit, dans `run`.
- La branche provisoire a disparu : si on ajoute une instruction sans l'écrire, le code ne compile plus.

## 5. Ce qui nous ferait changer d'avis

- Un cas caché attend `BadJump` quand la pile d'appels est pleine et la cible mauvaise.
- La version 2 de la spécification ajoute d'autres sauts absolus : les lignes répétées deviendraient une fonction.
