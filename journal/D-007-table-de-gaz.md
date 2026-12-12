# D-007 : la table de gaz, une fonction exhaustive dans `vm`

- **Identifiant** : D-007
- **Date** : 2026-12-12
- **Auteurs** : Yohan
- **Statut** : proposée
- **Commits concernés** : à renseigner au commit de `crates/vm/src/gas.rs`

## 1. Contexte

L'étape 4 du cycle B.2 prélève le gaz de l'instruction avant de l'exécuter. Le coût est la colonne « Gaz » de B.3, et
D.1 précise qu'elle « n'est ni monotone ni intuitive » : `STOREX` coûte plus que `LOADX`, `SHR` plus que `SHL`. Elle
s'applique telle quelle.

Le gaz consommé est normatif (invariants 1 et 6) : une seule unité d'écart avec un autre groupe est une divergence. Le
sujet annonce aussi, parmi les épreuves de soutenance, la « modification d'une règle de gaz » pour la version 2. Il faut
donc que la table soit à un seul endroit, facile à comparer à B.3 et facile à modifier.

D-001 sépare le format (`pbc`) de l'exécution (`vm`). Le gaz se trouve à la frontière : il est écrit dans le tableau
des instructions, mais il ne sert qu'à l'exécution.

## 2. Options envisagées

- **Option A** : une méthode `Instruction::gas()` dans `pbc`, à côté de `size()` et `opcode()`. Tout B.3 tient dans un
  seul fichier. Mais `pbc` porterait une règle d'exécution, et un changement de gaz toucherait la crate du format.
- **Option B** : une fonction `vm::gas::cost(instruction)`, avec un `match` exhaustif sur `pbc::Instruction`. `pbc`
  ne connaît que les octets. Le tableau B.3 est alors réparti sur deux crates : octets et tailles d'un côté, gaz de
  l'autre.
- **Option C** : un tableau `[u16; 256]` indexé par l'octet d'opcode. La lecture est directe, mais les 213 octets
  inconnus y ont une case dont la valeur ne veut rien dire, et le compilateur ne signale pas une instruction oubliée.

Pour le type du coût : `u16`, comme le budget (B.1 : `1..=65535`), ou un type plus large (`u32`, `u64`).

## 3. Ce que l'assistant IA a proposé

L'assistant (Claude) avait placé la table dans `vm::gas` dès `docs/ARCHITECTURE.md` (document non versionné). Le
2026-12-12, à la demande de Yohan, il a écrit `crates/vm/src/gas.rs` selon l'option B, et ajouté la dépendance de `vm`
vers `pbc` :

- `cost` est un `match` sans branche `_`, une instruction par ligne, dans l'ordre de B.3 ;
- le coût est un `u16` ;
- deux tests : l'un recopie la colonne « Gaz » par octet d'opcode et la compare à `cost`, l'autre vérifie les sommes
  que la spécification énonce elle-même.

Ce qui est à surveiller :

- Le premier test recopie la table une seconde fois. Il protège d'une faute de frappe faite d'un seul côté, pas d'une
  mauvaise lecture de B.3 faite deux fois. La liste est indexée par octet et non par nom de variante pour que les deux
  copies ne partagent pas la même erreur de nommage (`Shl` pris pour `Shr`, par exemple).
- Le second test est indépendant de notre lecture du tableau : E.3 dit que `SENSE 8`, `PUSHI16 2`, `AND` coûtent onze
  unités, que `DUP`, `PUSHI16`, `AND` en coûtent quatre, et qu'un `DIV` plus un `MOD` en coûtent quatorze ; D.1 dit que
  `LOAD`/`STORE` coûtent un de moins que `LOADX`/`STOREX`.
- Le fichier fait 146 lignes, dont 43 pour la table et 43 pour sa copie de test : le bloc dépasse la taille visée.

Vérifications faites (Rust 1.98.1) :

- `cargo fmt --check` et `cargo clippy --workspace --all-targets --locked -- -D warnings` passent ;
- 30 tests passent, dont les deux tests de `gas` et l'exemple de documentation ;
- `cargo tree -p vm` ne montre que `pbc` ;
- aucun `gas_used` du corpus n'est encore comparé : il faut la machine. Le cas 017 (`gas-non-monotonic-table`) et le
  cas 062 (`gas-load-and-store-cost-one-less-than-the-popped-forms`) seront les premiers juges.

## 4. Ce que nous avons décidé, et pourquoi

Orientation : option B avec un coût en `u16`, à valider en équipe.

- La frontière de D-001 est respectée : le gaz est une règle d'exécution (annexes B.2 et D), il vit avec la machine.
- Le `match` exhaustif oblige à donner un coût à toute instruction ajoutée à `pbc::Instruction`, même depuis une autre
  crate.
- Une ligne par instruction, dans l'ordre de B.3 : la table se relit en parallèle du tableau, et changer un coût en
  soutenance revient à changer un nombre sur une ligne.
- Avec un `u16`, le gaz restant et le coût ont le même type que le budget. La soustraction pourra se faire par
  `checked_sub`, dont le `None` est exactement `OutOfGas`, sans conversion.

## 5. Ce qui nous ferait changer d'avis

- Un `gas_used` du corpus diffère du nôtre alors que la table est juste : le problème serait dans l'ordre de
  prélèvement (B.2), pas ici, mais la fiche serait à compléter.
- La version 2 (H.2) fait dépendre le coût d'autre chose que de l'instruction, par exemple de la valeur d'un argument
  ou de la taille de la pile : `cost(instruction)` n'aurait plus assez d'informations.
- Le désassembleur (bonus) veut afficher le gaz de chaque ligne sans dépendre de `vm` : l'option A reviendrait sur la
  table.
