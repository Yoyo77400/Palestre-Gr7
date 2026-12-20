# D-008 : la pile de données, un tableau de 64 cases et une longueur

- **Identifiant** : D-008
- **Date** : 2026-12-20
- **Auteurs** : Yohan
- **Statut** : proposée
- **Commits concernés** : à renseigner au commit de `crates/vm/src/stack.rs`

## 1. Contexte

B.1 fixe la pile de données à 64 emplacements `i64`. La dépasser lève `StackOverflow`, dépiler une pile vide lève
`StackUnderflow`, et la pile est vidée au début de chaque tour.

Le sujet ajoute deux contraintes (§3) : aucune allocation dans la boucle d'un tour, les tampons étant « de taille fixe
et bornée », et aucun `panic` (invariant 5). D-002 interdit en plus `v[i]` et `a + b` dans le code normal.

## 2. Options envisagées

- **Option A** : un tableau `[i64; 64]` et une longueur `len`. La taille est dans le type : le tableau ne peut pas
  grandir, donc empiler ne peut pas allouer. Il faut écrire `push` et `pop` à la main.
- **Option B** : un `Vec<i64>` créé avec `Vec::with_capacity(64)`, et un `push` refusé quand la longueur vaut 64.
  `Vec::pop` rend déjà une `Option`. Mais rien dans le type n'empêche un `push` de trop, qui réallouerait : la règle
  « aucune allocation » tiendrait à un `if`, pas au type.
- **Option C** : un seul type générique, taille en paramètre (`Bounded<T, const N: usize>`), partagé avec la pile
  d'appels de 16 adresses. Une seule implémentation pour deux piles, mais un générique à constante est le genre de
  construction que D-004 a retirée du chargeur parce qu'elle sortait du cours, et il n'y a que deux usages.

## 3. Ce que l'assistant IA a proposé

L'assistant (Claude) avait proposé l'option A dans `docs/ARCHITECTURE.md` (document non versionné), sous le nom
`DataStack { slots: [i64; 64], len: usize }`. Le 2026-12-20, à la demande de Yohan, il a écrit
`crates/vm/src/stack.rs` :

- `push` écrit dans `slots.get_mut(len)` : quand `len` vaut 64, `.get_mut` rend `None`, et c'est `StackOverflow` ;
- `pop` prend la partie occupée, `slots.get(..len)`, et la découpe par le motif `[rest @ .., top]` : une pile vide ne
  correspond pas au motif, et c'est `StackUnderflow`. La nouvelle longueur est `rest.len()`, sans soustraction ;
- `clear` remet la longueur à zéro ;
- `new` est accompagné d'un `impl Default`, comme le veut l'usage. `#[derive(Default)]` ne convient pas : la
  bibliothèque standard ne le fournit pas pour un tableau de 64 éléments.

Ce qui est à surveiller :

- `push` incrémente la longueur par `wrapping_add(1)`. Rien ne peut déborder à cet endroit (`len` vaut au plus 63),
  mais clippy refuse `len + 1` (D-002). La forme est là pour la règle, pas pour le calcul.
- La branche `_` de `pop` couvre aussi un cas impossible, `len` supérieur à 64. Seuls `push`, `pop` et `clear`
  modifient `len`, et aucun ne peut l'y amener.
- `pop` et `clear` ne remettent pas les cases à zéro. Les anciennes valeurs restent dans le tableau mais ne sont plus
  atteignables, et la pile ne figure pas dans un `RESULT` (K.9).
- `DUP`, `SWAP`, `OVER` et `ROT` ne sont pas des méthodes de la pile : ils seront écrits avec `push` et `pop`. Il
  faudra vérifier sur le corpus (cas 010, `OVER` sur une seule valeur) que les fautes sortent bien ainsi.

Vérifications faites (Rust 1.98.1) :

- `cargo fmt --check` et clippy avec `-D warnings` sur tout le workspace passent ;
- 36 tests passent, dont quatre pour la pile : ordre de sortie, pile vide, 65ᵉ `push` refusé sans rien changer aux
  64 valeurs en place, et `clear`.

## 4. Ce que nous avons décidé, et pourquoi

Orientation : option A, à valider en équipe.

- La borne de B.1 est dans le type. « Aucune allocation dans la boucle » ne dépend d'aucune vérification : un tableau
  ne s'agrandit pas.
- Les deux seules façons d'échouer sont les deux fautes de B.1, rendues par un `Result`. Il n'y a ni indexation ni
  `unwrap`.
- L'interface tient en quatre fonctions (`new`, `push`, `pop`, `clear`), assez peu pour être réécrite au clavier.
- La pile d'appels sera un second type, écrit de la même façon : deux fois trente lignes simples plutôt qu'un
  générique à expliquer.

## 5. Ce qui nous ferait changer d'avis

- La pile d'appels, puis la trace, se révèlent être trois copies du même code : l'option C aurait alors ses trois
  usages.
- Une mesure (`criterion`) montre que `SWAP` ou `ROT`, écrits en `pop` puis `push`, pèsent sur le temps d'un tour :
  des méthodes qui échangent les cases en place se justifieraient.
- Le fuzzing ou un test de propriété trouve une suite de `push`, `pop` et `clear` qui laisse `len` hors de `0..=64`.
