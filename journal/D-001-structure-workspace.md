# D-001 : structure du dépôt en workspace Cargo à cinq crates

- **Identifiant** : D-001
- **Date** : 2026-11-02 (décision appliquée le 2026-09-19, fiche rédigée après coup)
- **Auteurs** : Yohan
- **Statut** : adoptée
- **Commits concernés** : 27ad046

## 1. Contexte

Le premier commit (2b52973) contenait un seul paquet Cargo, `project-vm`, avec `src/main.rs`. Cette forme ne répond pas
à trois exigences du sujet :

- la grille d'évaluation (§5) demande une « séparation nette entre le format PBC (`pbc`), le moteur d'exécution et la
  couche réseau (`exec`) » ;
- la commande imposée est `palestre exec --listen <adresse>` (§2, K.0) : le binaire doit s'appeler `palestre` ;
- `serde` ne doit jamais entrer dans la boucle interne de la machine (§3).

Il faut donc choisir où poser les frontières entre ces parties, et ce qui les fait respecter.

## 2. Options envisagées

- **Option A** : une seule crate, découpée en modules (`src/pbc/`, `src/vm/`, `src/exec/`). Il n'y a qu'un `Cargo.toml`
  et aucune configuration à partager, mais n'importe quel module peut appeler n'importe quel autre. La séparation dépend
  de la relecture, et `serde` devient accessible partout dès qu'il est ajouté.
- **Option B** : un workspace avec une crate par couche, toutes créées dès le départ (`pbc`, `vm`, `arena`, `exec`,
  `palestre`). Le compilateur impose le sens des dépendances et la liste des crates est stable, mais il y a cinq
  manifestes à tenir, et des crates vides tant que leur étape n'a pas commencé.
- **Option C** : le même workspace, avec chaque crate créée quand elle devient nécessaire. Aucune crate n'est vide, mais
  la liste `members` change à chaque étape.

## 3. Ce que l'assistant IA a proposé

Le 2026-09-13, l'assistant a produit un document d'architecture (`docs/ARCHITECTURE.md`, non versionné, car `/docs` est
dans `.gitignore`). Il y écrivait :

> Trois couches imposées par la grille d'évaluation (format `pbc` / moteur / réseau `exec`), plus le monde de jeu et la
> CLI.

Le document listait les crates `pbc`, `vm`, `arena`, `exec` et `palestre`, plus `pasm` pour le bonus d'assembleur, avec
ce sens de dépendance : `pbc` en bas, `vm` au-dessus, `arena` et `exec` au-dessus de `vm`, `palestre` au sommet.

Après lecture du dépôt, l'assistant a signalé que `Cargo.toml` décrivait « un **projet unique** nommé `project-vm`, pas
un workspace », et a donné ce manifeste racine :

```toml
[workspace]
resolver = "3"
members = ["crates/pbc", "crates/vm", "crates/arena", "crates/exec", "crates/palestre"]
```

Quand Yohan a proposé de ne pas tout créer tout de suite, l'assistant a recommandé l'option C : « seulement `crates/pbc`
et `crates/vm` » dans l'immédiat, puis `arena` à l'étape 9, `palestre` à l'étape 10 et `exec` à l'étape 11. Cette
recommandation n'a pas été suivie (voir section 4).

La compréhension était partielle au moment de l'adoption : pendant la mise en place, Yohan décrivait encore `pbc` comme
« le coeur de la vm », et l'assistant a corrigé ce point (le cœur est `vm`, `pbc` lit et décrit le programme).

Vérifications faites :

- `cargo build` a d'abord échoué avec `no targets specified in the manifest`, car la racine gardait une section
  `[package]`. Une fois cette section retirée, le workspace a compilé.
- Le 2026-09-19, `cargo clippy --workspace --all-targets --locked -- -D warnings` et
  `cargo test --workspace --locked` passaient sur les cinq crates.

Les crates étant presque vides, aucune frontière n'a encore été éprouvée par du vrai code.

L'assistant a préparé le texte de cette fiche le 2026-11-02, à partir de l'historique Git et de la conversation. Il reste
à le relire en équipe.

## 4. Ce que nous avons décidé, et pourquoi

L'option B est retenue, avec cinq crates créées d'un seul coup dans 27ad046. `pasm` n'existe pas, car ce bonus n'est pas
commencé.

Raisons techniques :

- Cargo refuse les dépendances circulaires : `vm` dépend de `pbc`, donc `pbc` ne peut pas appeler `vm`. La séparation
  demandée par la grille est vérifiée à la compilation et ne repose plus sur la relecture.
- Une crate ne peut utiliser que ce qu'elle déclare. Tant que `vm` ne déclare pas `serde`, sa liste de dépendances
  garantit la règle du §3.
- La crate `palestre` porte le nom imposé et remplace `project-vm`.

L'option C recommandée par l'assistant n'a pas été appliquée : `arena` et `exec` existent mais restent vides en attendant
leurs étapes. Cela fait deux crates vides à compiler, mais la liste `members` n'a plus à changer.

## 5. Ce qui nous ferait changer d'avis

- Une dépendance circulaire devient nécessaire, par exemple un type que `pbc` et `vm` doivent se partager dans les deux
  sens : la frontière serait mal placée.
- Une seule règle modifiée par la version 2 de la spécification (H.2) oblige à toucher trois crates ou plus : le
  découpage disperserait ce qui devrait être localisé.
- À la fin de J3, `arena` ou `exec` tient en quelques fonctions sans valeur propre : la crate pourrait redevenir un
  module.
