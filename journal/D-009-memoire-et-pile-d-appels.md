# D-009 : la mémoire, une seule lecture et une seule écriture à adresse `i64` ; la pile d'appels en `usize`

- **Identifiant** : D-009
- **Date** : 2026-12-20
- **Auteurs** : Yohan
- **Statut** : proposée
- **Commits concernés** : à renseigner au commit de `crates/vm/src/memory.rs` et `crates/vm/src/call_stack.rs`

## 1. Contexte

B.1 donne à chaque agent 256 cellules `i64`, aux adresses `0..=255`, persistantes d'un tour à l'autre. Une adresse
hors bornes lève `OutOfBounds`. Quatre instructions y accèdent, de deux façons (D-005) :

- `LOADX` et `STOREX` dépilent leur adresse, un `i64` quelconque, négatif compris ;
- `LOAD k` et `STORE k` la portent en opérande `u8`, pour qui `OutOfBounds` est « inatteignable par construction »
  (B.5).

B.1 fixe aussi la pile d'appels à 16 adresses de retour, avec `CallStackOverflow` et `CallStackUnderflow`.

D-002 interdit `cells[i]` dans le code normal : tout accès passe par `.get`, qui rend une `Option`.

## 2. Options envisagées

Pour la mémoire :

- **Option A** : une seule paire, `load(addr: i64)` et `store(addr: i64, value)`, qui rendent un `Result`. `LOAD k`
  convertit son `u8` en `i64` et passe par le même chemin. Un seul endroit vérifie les bornes. En contrepartie, le
  `Result` de `LOAD k` ne peut jamais être une erreur, et le type ne le dit pas.
- **Option B** : deux paires, l'une en `i64` qui rend un `Result`, l'autre en `u8` qui ne peut pas échouer. Le type
  dit la garantie de B.5. Mais `.get(usize::from(k))` rend quand même une `Option` : il faudrait une branche morte
  qui invente une valeur, ou un `#[allow(clippy::indexing_slicing)]`.
- **Option C** : un `Vec<i64>` de 256 éléments. Écarté pour la même raison que dans D-008 : la taille ne serait plus
  dans le type.

Pour le type d'une adresse de retour : `usize`, le type du `pc` de `decode_at`, ou `u32`, plus petit et de taille
identique sur toutes les machines.

## 3. Ce que l'assistant IA a proposé

`docs/ARCHITECTURE.md` (document non versionné) prévoyait une « `Memory` (`[i64; 256]` indexée par `u8`) » et une
`CallStack` en `u32`. Le 2026-12-20, à la demande de Yohan, l'assistant (Claude) a écrit autre chose sur ces deux
points, et l'a signalé :

- `crates/vm/src/memory.rs` suit l'option A. `usize::try_from(addr)` refuse une adresse négative, `.get(index)`
  refuse une adresse trop grande, et les deux refus rendent `OutOfBounds` ;
- `crates/vm/src/call_stack.rs` range des `usize`, pour que l'adresse de retour ait le même type que le `pc` passé à
  `decode_at`, sans conversion à chaque `CALL` et chaque `RETURN` ;
- `CallStack` reprend `DataStack` ligne pour ligne (D-008), avec un autre type rangé et deux autres fautes.

Ce qui est à surveiller :

- D-005 écrit que pour `LOAD k` « la machine n'aura aucune borne à tester ». Avec l'option A, le test de borne est
  bien exécuté, il ne peut simplement jamais échouer. La faute reste impossible ; c'est la phrase de D-005 qui était
  trop forte.
- `Memory` dérive `Clone` mais pas `Copy`. L'instantané d'un tour (E.2) devra donc s'écrire `memory.clone()` : une
  copie de 2 048 octets qui se voit dans le code.
- `Memory` n'a encore ni constructeur à partir de 256 valeurs (`EXEC.mem`), ni lecture de l'ensemble
  (`RESULT.mem`). Ils viendront avec ce qui les appelle.
- `CallStack` et `DataStack` sont deux copies du même code : D-008 l'avait prévu et dit ce qui ferait changer d'avis.

Vérifications faites (Rust 1.98.1) :

- `cargo fmt --check` et clippy avec `-D warnings` sur tout le workspace passent ;
- 43 tests passent, dont trois pour la mémoire (zéros au départ, adresses 0 et 255, refus de `-1`, `256`,
  `i64::MIN` et `i64::MAX` sans modification) et quatre pour la pile d'appels (ordre, vide, 17ᵉ appel, `clear`).

## 4. Ce que nous avons décidé, et pourquoi

Orientation : option A pour la mémoire, `usize` pour les adresses de retour, à valider en équipe.

- Un seul endroit vérifie les bornes de la mémoire. Il n'y a ni branche morte ni exception aux règles de D-002.
- La garantie de B.5 sur `LOAD k` reste vraie par le type de l'opérande (`u8`, dans `pbc::Instruction`), même si
  `Memory` ne la répète pas.
- Une adresse de retour est un `pc` : même type, aucune conversion entre la pile d'appels et le décodeur.
- La mémoire ne se vide jamais elle-même : elle n'a pas de `clear`, et c'est ce qui la distingue des deux piles.

## 5. Ce qui nous ferait changer d'avis

- Le calcul des cibles de saut (B.4) se fait mieux dans un autre type que `usize` : la pile d'appels suivrait le
  type retenu pour `pc`.
- Un test ou le fuzzing montre un `OutOfBounds` sur `LOAD k` ou `STORE k`.
- Une mesure montre que la double vérification (`try_from` puis `.get`) pèse sur `LOAD k` : l'option B, avec son
  exception documentée, se discuterait.
