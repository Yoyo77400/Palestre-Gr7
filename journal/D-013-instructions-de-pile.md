# D-013 : les instructions de pile, écrites avec `push` et `pop` seulement

- **Identifiant** : D-013
- **Date** : 2026-12-20
- **Auteurs** : Yohan
- **Statut** : proposée
- **Commits concernés** : à renseigner au commit de `crates/vm/src/machine.rs` et `crates/vm/tests/corpus.rs`

## 1. Contexte

Huit instructions de B.3 ne font que déplacer des valeurs : `CONST k`, `PUSHI16 n`, `DROP`, `DUP`, `SWAP`, `OVER`,
`ROT` et `CONSTX`. `DataStack` (D-008) n'offre que `push`, `pop` et `clear`.

B.3 prévient que sa notation de pile est un piège : dans `a b c -- b c a`, le nom le plus proche de `--` est le
sommet. `c` est donc dépilé le premier.

Deux cas du corpus cadrent `CONSTX` : sur une pile vide, c'est `StackUnderflow` et jamais `BadConst` (047b) ; un
index dépilé de 65 536 est `BadConst` et non `constants[0]` (048b), ce qui exclut de le tronquer en `u16`.

## 2. Options envisagées

- **Option A** : écrire chaque instruction avec `pop` et `push`, en nommant les valeurs comme la colonne « Pile » de
  B.3. `ROT` dépile `c`, `b`, `a` puis empile `b`, `c`, `a`. Rien à ajouter à `DataStack`, et les fautes
  `StackUnderflow` et `StackOverflow` viennent toutes seules par `?`. En contrepartie, quand une instruction faute à
  mi-chemin, la pile est déjà en partie modifiée, et `DUP` fait trois opérations là où une suffirait.
- **Option B** : donner à `DataStack` des méthodes d'accès en profondeur (`peek(n)`, `swap_top`, `rotate3`) qui
  vérifient la hauteur avant de toucher quoi que ce soit. Aucun état intermédiaire, moins d'opérations. Mais cinq
  méthodes de plus à écrire, tester et expliquer, pour un écart que personne ne peut observer.

Pour l'index de constante, même question que D-009 pour l'adresse mémoire : une seule fonction qui prend un `i64`
(`CONST` y convertit son `u16`), ou deux chemins.

## 3. Ce que l'assistant IA a proposé

Le 2026-12-20, à la demande de Yohan, l'assistant (Claude) a écrit l'option A dans `execute`, avec une fonction
privée `constant(constants, k: i64)` qui sert `CONST` et `CONSTX`. Il a aussi avancé `TRACE`, prévue au bloc B16, et
l'accesseur `Machine::trace()` : sans elle aucun résultat n'est visible, donc aucun cas du corpus n'est vérifiable.

Il a ajouté `crates/vm/tests/corpus.rs`, qui rejoue onze cas du corpus et compare `gas_used`, `fault` et `trace`.

Ce qui est à surveiller :

- **Les résultats attendus de ce test sont recopiés à la main** des `expected.json` du corpus 1.9.0. Une faute de
  copie est possible, et le tableau ne suit pas une mise à jour du corpus. Il est provisoire : le banc de conformité
  devra lire les fichiers lui-même.
- Le test ne compare ni `mem` ni `act`, que ces cas ne touchent pas.
- L'assistant avait d'abord mis douze cas. Le douzième, 048b, a échoué : il utilise `SHL`, pas encore écrit, et la
  branche provisoire de D-012 a rendu `BadOpcode` avec un gaz de 5 au lieu de 7. Le cas a été retiré du tableau ; il
  reste couvert par un test unitaire qui dépile un index égal à la taille de la table. C'est le genre d'erreur que
  la branche provisoire peut cacher ailleurs.
- L'état de la pile après une faute à mi-instruction n'est pas celui d'avant l'instruction. Ce n'est observable ni
  dans un `RESULT` (la pile n'y figure pas) ni au tour suivant (elle est vidée).

Vérifications faites (Rust 1.98.1) :

- `cargo fmt --check` et clippy avec `-D warnings` sur tout le workspace passent ;
- 70 tests passent, dont onze nouveaux tests unitaires (un par instruction, les sept dépassements par le bas avec
  leur gaz, `DUP` et `OVER` sur une pile pleine, la trace après une faute et au tour suivant) ;
- onze cas du corpus donnent le `gas_used`, la `fault` et la `trace` attendus : 004, 005, 007, 008, 009, 010, 040,
  046, 046b, 047b et 048.

## 4. Ce que nous avons décidé, et pourquoi

Orientation : option A, à valider en équipe.

- Le code se relit ligne à ligne contre la table de B.3, avec les mêmes lettres. C'est ce qu'il faudra faire au
  clavier le jour où la spécification change un effet de pile.
- Aucune fonction de plus dans `DataStack` : ses deux contrôles de borne suffisent à produire les deux fautes.
- L'écart avec l'option B n'est pas observable, et le coût (quelques copies de `i64`) est sans rapport avec celui
  d'un rappel réseau.
- `constant` en `i64` : un seul test de borne, et un index négatif ou trop grand est refusé sans conversion qui
  tronque.

## 5. Ce qui nous ferait changer d'avis

- Une version de la spécification rend la pile visible après une faute.
- Une mesure montre que ces instructions pèsent dans le temps d'un tour.
- Une nouvelle instruction va chercher plus profond que trois valeurs (`PICK n`) : `pop` et `push` ne suffiraient
  plus, et l'accès en profondeur de l'option B deviendrait nécessaire.
