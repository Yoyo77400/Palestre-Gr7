# D-008 : le type `Fault` et la pile de données

- **Identifiant** : D-008
- **Date** : 2026-12-20
- **Auteurs** : Fouad
- **Statut** : proposée
- **Commits concernés** : `vm : type Fault`, `vm : pile de données`

## 1. Contexte

Le moteur (jalon J2) a besoin de deux briques avant la première instruction : un type pour dire pourquoi un tour
s'arrête (B.5), et la pile de données de 64 valeurs (B.1). D-003 a déjà décidé que `BadHeader` reste dans
`pbc::LoadError` et que `vm::Fault` porte les quinze autres fautes.

## 2. Options envisagées

- **Fautes** : réutiliser `pbc::DecodeError` tel quel dans la machine, ou le convertir en `Fault` avec `From`.
- **Pile** : un tableau `[i64; 64]` avec un compteur, ou un `Vec<i64>` dont on borne la longueur à 64.

## 3. Ce que l'assistant IA a proposé

L'assistant (Claude) a écrit `crates/vm/src/fault.rs` et `crates/vm/src/stack.rs` le 2026-12-20, à la demande de
Fouad :

- `Fault` : quinze variantes, `name()` renvoie la chaîne exacte de B.5 par un `match` exhaustif, et
  `From<DecodeError>` convertit les trois refus du décodeur ;
- `Stack` : un `Vec<i64>`, `push` renvoie `StackOverflow` à la 65e valeur, `pop` renvoie `StackUnderflow` sur une pile
  vide, `clear` pour le début de tour.

Vérifications faites : `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` et
`cargo test --workspace --locked` passent.

## 4. Ce que nous avons décidé, et pourquoi

Orientation, à valider en équipe :

- `From<DecodeError>` : la machine pourra écrire `decode_at(code, pc)?` et obtenir directement la bonne faute.
- `Vec<i64>` plutôt qu'un tableau : pas d'indexation ni d'addition sur un compteur, donc rien à justifier face aux
  règles clippy du projet (`indexing_slicing`, `arithmetic_side_effects`), et le code reste au niveau du cours.

## 5. Ce qui nous ferait changer d'avis

- Les instructions `DUP`, `SWAP`, `OVER`, `ROT` demandent de lire sous le sommet : si les écrire avec `pop` et `push`
  devient lourd, on ajoutera une lecture par position.
- Une mesure montre que l'allocation du `Vec` compte : on passerait au tableau fixe.
