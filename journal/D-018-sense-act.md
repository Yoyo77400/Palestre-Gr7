# D-018 : `SENSE` et `ACT`, et une seule action par tour

- **Identifiant** : D-018
- **Date** : 2026-12-31
- **Auteurs** : Guillaume
- **Statut** : proposée
- **Commits concernés** : à renseigner au commit de `crates/vm/src/machine.rs`

## 1. Contexte

`SENSE` pose une question au monde, `ACT` lui demande une action. La machine ne connaît pas la grille : elle passe par
le trait `Environment` de D-011.

Un agent n'a droit qu'à une action par tour, réussie ou non. La deuxième lève `AlreadyActed` (E.4).

## 2. Options envisagées

Qui retient que l'agent a déjà agi :

- **Option A** : la machine, avec un booléen `acted` remis à `false` au début de chaque tour.
- **Option B** : l'environnement. La machine serait plus simple, mais chaque monde (arène, exécuteur, tests) devrait
  refaire le contrôle, et `Environment::act` ne peut pas rendre de faute.

## 3. Ce que l'assistant IA a proposé

L'assistant (Claude) a proposé l'option A, les deux blocs et les tests, que j'ai saisis.

Ce qui est à surveiller :

- La spécification ne dit pas quelle faute l'emporte quand il y en a plusieurs. Nous vérifions dans cet ordre : pile
  vide, action inconnue, action déjà faite. Aucun cas du corpus public ne le couvre.
- `acted` ne retient pas quelle action a été tentée. `palestre exec` devra la renvoyer dans `RESULT`.
- Les cas 032 et 060 du corpus ne sont pas encore joués : le test du corpus n'a pas d'environnement qui répond.

Vérifications faites (Rust 1.98.1) :

- `cargo fmt --check` et clippy avec `-D warnings` sur tout le workspace passent ;
- 109 tests passent, dont sept nouveaux tests unitaires.

La branche provisoire de D-012 couvre encore 4 instructions.

## 4. Ce que nous avons décidé, et pourquoi

Orientation : option A, à valider en équipe.

C'est la machine qui retient `acted`, parce que cela évite de dupliquer le code de vérification dans chaque environnement.

## 5. Ce qui nous ferait changer d'avis

- `palestre exec` a besoin de l'action tentée : `acted` deviendrait une `Option` qui contient l'action et son résultat.
- Un cas caché du corpus montre un autre ordre entre les fautes.