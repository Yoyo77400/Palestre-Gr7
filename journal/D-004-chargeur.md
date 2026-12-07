# D-004 : le chargeur `.pbc`, un curseur borné et un `Program` qui n'existe que valide

- **Identifiant** : D-004
- **Date** : 2026-12-07
- **Auteurs** : Fouad
- **Statut** : proposée
- **Commits concernés** : 8e3b413, b7944aa, 5d6d214, 331bb39, eafbcd0, 702c9b7

## 1. Contexte

Le chargeur est la première pièce du niveau minimal (§2, MVP 1) et du jalon J1. L'annexe A.1 fixe sept champs, et A.2
exige qu'aucune suite d'octets, « y compris une suite aléatoire, tronquée ou construite pour nuire », ne provoque de
`panic`, d'allocation non bornée ni de lecture hors limites. Toute violation produit `BadHeader`.

D-002 interdit déjà `v[i]`, `unwrap()` et `a + b` dans le code normal. Il faut donc lire des champs à des décalages qui
dépendent du fichier (la table des constantes a une taille variable) sans indexation ni calcul qui puisse déborder.

D-003 (proposée) oriente vers un type d'erreur propre à `pbc`, séparé des fautes d'exécution de `vm`.

## 2. Options envisagées

- **Option A** : lire chaque champ à son décalage avec `bytes.get(début..fin)`. Aucune structure en plus, mais chaque
  décalage après la table des constantes doit être calculé (`8 + 8 × const_count`), avec `checked_mul` et `checked_add`
  à chaque étape, et une erreur de calcul se voit mal à la relecture.
- **Option B** : un petit curseur `Reader` qui « prend » les `n` octets suivants ou rend `Truncated`. Les champs se
  lisent dans l'ordre du tableau A.1, sans aucun décalage écrit à la main. Il y a un type de plus à expliquer.
- **Option C** : une bibliothèque d'analyse binaire (`nom`, `binrw`). Moins de code, mais une dépendance de plus pour
  sept champs, et un code plus difficile à expliquer sans réseau en soutenance.

## 3. Ce que l'assistant IA a proposé

L'assistant (Claude) a écrit le code des commits ci-dessus le 2026-12-07, à la demande de Fouad, en petits commits :
l'option B, le type `LoadError` détaillé (`Truncated`, `BadMagic`, `BadVersion`, `BadFlags`, `TooManyConstants`,
`BadCodeLength`, `TrailingBytes`) dont `name()` rend toujours `"BadHeader"`, et un `Program` aux champs privés qu'on
n'obtient que par `Program::load`.

Ce qui n'a pas marché :

- La CI était rouge depuis 0392443 : le fichier `Clippy.toml` (C majuscule) n'est pas lu sous Linux, donc les tests de
  `instructions.rs` étaient refusés pour `indexing_slicing`. C'est l'incident prévu dans D-002. Corrigé par le
  renommage en `clippy.toml` (8e3b413).
- La première version des tests appelait `unwrap()` dans une fonction d'aide (`file`). Clippy l'a refusée :
  `allow-unwrap-in-tests` ne couvre que les fonctions `#[test]`, pas les fonctions d'aide d'un test d'intégration.
- La première version du code sortait du cours sans nécessité : une fonction générique sur une constante
  (`array::<N>()` avec `TryFrom`), `split_at_checked`, des `impl Display` et `Error` que rien n'utilisait, et un
  générateur pseudo-aléatoire (xorshift) dans les tests. Le §3 du sujet prévient que ce qui sort du cours est interrogé
  en priorité. Fouad a demandé de revenir à ce que le cours couvre : 702c9b7 lit chaque entier par un `match` sur les
  octets pris (`&[a, b] => u16::from_be_bytes([a, b])`), coupe avec `.get(..n)` comme le demande D-002, et remplace
  le générateur par un test exhaustif des 65 536 fichiers de deux octets.

Vérifications faites (Rust 1.98.1) :

- `cargo clippy --workspace --all-targets --locked -- -D warnings` et `cargo fmt --check` passent ;
- les 65 programmes du corpus public (`crates/pbc/tests/corpus/`, copiés de `corpus/*/*/program.pbc`) se chargent,
  sauf les trois cas `header`, refusés avec `BadHeader` ;
- chaque troncature d'un fichier valide rend `Truncated`, ainsi que les 65 536 fichiers de deux octets ; aucune des
  modifications d'un octet d'un fichier valide ne provoque de `panic`.

## 4. Ce que nous avons décidé, et pourquoi

Orientation : option B, à valider en équipe.

- Le curseur supprime les décalages calculés à la main : chaque lecture vérifie elle-même qu'il reste assez d'octets
  (`.get(..n)` rend `None` au lieu de paniquer).
- L'allocation est bornée : `const_count` est comparé à 4095 avant la boucle des constantes, et `code_len` à 65535
  avant de copier le code.
- `Program` n'a pas de constructeur public autre que `load` : un programme invalide n'est pas représentable (§5), et
  `vm` n'aura pas à revérifier l'en-tête.
- `LoadError` réalise la moitié `pbc` de D-003 : le détail sert au diagnostic, le nom observable reste `BadHeader`.

## 5. Ce qui nous ferait changer d'avis

- Le fuzzing (`cargo fuzz`, bonus) trouve une entrée qui fait paniquer `Program::load`.
- La version 2 de la spécification (H.2) ajoute des sections au format : un curseur linéaire suffirait-il encore ?
- L'exécuteur (K.3, `SUBMIT`) a besoin du détail de l'erreur côté client : le nom unique `BadHeader` ne suffirait plus.
