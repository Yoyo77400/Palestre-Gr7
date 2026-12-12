# D-005 : le jeu d'instructions aligné sur la spécification 1.9.0, `LoadX`/`StoreX` et `Load(u8)`/`Store(u8)`

- **Identifiant** : D-005
- **Date** : 2026-12-11
- **Auteurs** : Yohan
- **Statut** : proposée
- **Commits concernés** : 0392443 (version à 41 instructions) ; le commit de la correction reste à renseigner

## 1. Contexte

Le tableau B.3 de la spécification 1.9.0 compte 43 instructions. `crates/pbc/src/instructions.rs`, commité le
2026-12-06 (0392443), en déclarait 41, le nombre qu'annonce `docs/ROADMAP.md`, écrit sur la 1.8.0.

Les deux instructions absentes sont celles que la 1.9.0 a ajoutées pour accéder à la mémoire à une adresse fixe :

| Octet  | Mnémonique | Opérande | Pile        | D'où vient l'adresse        |
|--------|------------|----------|-------------|-----------------------------|
| `0x30` | `LOADX`    | aucun    | `addr -- v` | dépilée, donc calculée      |
| `0x31` | `STOREX`   | aucun    | `v addr --` | dépilée                     |
| `0x32` | `LOAD k`   | `u8`     | `-- v`      | écrite dans le code         |
| `0x33` | `STORE k`  | `u8`     | `v --`      | écrite dans le code         |

Nos variantes `Load` et `Store` portaient le nom des nouvelles instructions mais l'octet des anciennes (`0x30` et
`0x31`). Le décodeur, qui reste à écrire, aurait lu `0x32` comme un octet inconnu et rendu `BadOpcode` sur les cas 062
et 063 du corpus public. Le niveau minimal (§2 du sujet) cite pourtant `LOAD`/`STORE` parmi les instructions à couvrir.

## 2. Options envisagées

- **Option A** : renommer `Load`/`Store` en `LoadX`/`StoreX` et ajouter `Load(u8)` et `Store(u8)`. Chaque variante
  porte alors le nom de sa ligne dans B.3. Il faut toucher les deux `match` et les trois tests.
- **Option B** : garder `Load`/`Store` pour `0x30`/`0x31` et nommer les nouvelles `LoadK`/`StoreK`. Moins de lignes
  changent, et B.3 dit que les mnémoniques sont indicatifs. Mais `Load` dans notre code désignerait `LOADX` dans la
  spécification : une confusion assurée en soutenance et à la séance d'interopérabilité.
- **Option C** : une seule variante par opération, `Load(Address)` et `Store(Address)`, avec un `enum Address` à deux
  cas (dépilée, ou fixe sur un `u8`). L'énumération compte deux variantes de moins, mais l'octet, la taille et le gaz
  dépendent alors d'une valeur imbriquée, et l'énumération ne suit plus B.3 ligne à ligne.

## 3. Ce que l'assistant IA a proposé

L'assistant (Claude) a relevé l'écart le 2026-12-11, pendant un état des lieux du dépôt demandé par Yohan, en comparant
`instructions.rs` au tableau B.3. Il a proposé l'option A et écrit la modification :

- `Load`/`Store` deviennent `LoadX`/`StoreX`, comme `JmpX` et `CallX` déjà en place ;
- `Load(u8)` et `Store(u8)` arrivent, avec une taille de 2 octets ;
- les tests passent de 41 à 43 instructions et vérifient les quatre octets `0x30` à `0x33`.

Ce qui n'a pas marché :

- L'information existait depuis le 2026-11-02 : D-003 note que la 1.9.0 ajoute `LOAD k` et `STORE k`. Le code commité
  un mois plus tard a quand même suivi le compte de la feuille de route, restée sur la 1.8.0.
- Les tests ne pouvaient pas voir l'écart. La liste `ALL` est écrite à partir de l'énumération elle-même : elle
  vérifie que nos opcodes sont uniques et nos tailles cohérentes, pas que le tableau B.3 est complet.
  `opcodes_match_spec` ne contrôlait que neuf octets choisis à la main.
- Le test du corpus ne pouvait pas le voir non plus : le chargeur accepte les cas 062 et 063 sans regarder leur code.

Vérifications faites (Rust 1.98.1) :

- `cargo fmt --check` et `cargo clippy --workspace --all-targets --locked -- -D warnings` passent ;
- les 19 tests passent ;
- les cas 062 et 063 ne sont pas encore exécutés : il n'y a ni décodeur ni machine.

## 4. Ce que nous avons décidé, et pourquoi

Orientation : option A, à valider en équipe.

- Un nom de variante renvoie à une seule ligne de B.3, celle du même mnémonique. Le suffixe `X` marque partout la
  forme qui dépile son argument (`LoadX`, `StoreX`, `JmpX`, `CallX`).
- L'opérande de `Load` et `Store` est un `u8`, donc il vaut entre 0 et 255, exactement les indices de la mémoire (B.1).
  `Fault::OutOfBounds` est impossible pour ces deux instructions, et la machine n'aura aucune borne à tester : B.5 le
  dit en toutes lettres. Avec `LoadX` et `StoreX`, l'adresse est un `i64` dépilé, et le test de borne sera obligatoire.
- Confondre `Load` et `LoadX` ne compile pas : l'une attend une opérande, l'autre non.
- Les `match` de `size()` et `opcode()` sont exhaustifs, sans branche `_`. Le compilateur a refusé de continuer tant
  que les deux nouvelles variantes n'avaient ni taille ni octet. Il en ira de même pour la version 2 (H.2).

## 5. Ce qui nous ferait changer d'avis

- Une autre ligne de B.3 se révèle absente ou fausse : les contrôles ponctuels ne suffisent pas, il faudrait un test
  qui compare les 256 octets au tableau entier. Ce test est prévu avec le décodeur.
- Les cas 062 ou 063 échouent, une fois la machine écrite, pour une raison qui tient à la forme des variantes.
- La version 2 ajoute une troisième façon de désigner une adresse : le suffixe `X` ne suffirait plus, et l'option C
  redeviendrait la plus simple.
