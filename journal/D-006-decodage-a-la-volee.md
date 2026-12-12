# D-006 : le décodeur, une instruction lue à la demande à une adresse, sans table préparée au chargement

- **Identifiant** : D-006
- **Date** : 2026-12-11
- **Auteurs** : Yohan
- **Statut** : proposée
- **Commits concernés** : à renseigner au commit de `crates/pbc/src/decode.rs`

## 1. Contexte

Le cycle B.2 commence par trois étapes de lecture, dans un ordre normatif :

1. `pc >= code_len` ⇒ `PcOutOfRange` ;
2. opcode inconnu ⇒ `BadOpcode` ;
3. opérande qui dépasse `code_len` ⇒ `Truncated`.

A.3 ajoute deux contraintes. Un saut peut atterrir au milieu d'une instruction, pourvu que l'octet visé vaille `0x43` :
le décodage reprend à cet octet. Et « décoder à un décalage ne demande jamais de savoir ce qui le précède ».

Ces trois fautes sont des fautes de tour, pas des refus de chargement (A.2 ne contrôle que l'en-tête). Un programme qui
contient un octet inconnu se charge, s'exécute, consomme du gaz, et ne faute que si `pc` atteint cet octet : c'est ce
que testent les cas 004 à 007 du corpus.

D-001 place le format dans `pbc` et l'exécution dans `vm`, et `pbc` ne peut pas dépendre de `vm`.

## 2. Options envisagées

- **Option A** : une fonction `decode_at(code, pc)` appelée à chaque pas. Elle ne lit que l'octet à `pc` et son
  opérande. Rien n'est préparé, rien n'est alloué. Le même octet peut être décodé plusieurs fois dans une boucle.
- **Option B** : décoder tout le code au chargement, dans un `Vec<Instruction>` rangé par instruction. L'exécution
  n'aurait plus qu'à lire un tableau. Mais un saut au milieu d'une opérande n'a pas de case dans ce tableau. Il
  faudrait alors une case par octet (jusqu'à 65 535), chacune contenant une instruction ou une faute, puisque la faute
  ne doit sortir que si `pc` y arrive.
- **Option C** : refuser au chargement tout programme qui contient un octet inconnu ou une opérande tronquée. C'est
  le plus simple à exécuter ensuite, mais ce n'est pas conforme : le cas 004 attend un `BadOpcode` pendant le tour,
  avec son gaz consommé, et non un `bad_program` au `SUBMIT`.

Deuxième question, où ranger les fautes de décodage :

- **Dans `pbc`**, un type `DecodeError` à trois variantes, que `vm` convertira en `Fault`. Les trois noms existent
  alors à deux endroits.
- **Dans `vm`**, avec le décodeur. Aucune conversion, mais un désassembleur (bonus) devrait dépendre de la machine
  pour lire du code.

## 3. Ce que l'assistant IA a proposé

L'assistant (Claude) avait proposé l'option A et `pbc::DecodeError` dans `docs/ROADMAP.md`, étape 3 (document non
versionné), et D-003 le rappelle. Le 2026-12-11, à la demande de Yohan, il a écrit `crates/pbc/src/decode.rs` :

- `decode_at` coupe le code avec `code.get(pc..)` puis sépare l'opcode du reste par un motif de tranche
  (`[opcode, operand @ ..]`), sans indexation ni addition, comme l'exige D-002 ;
- un `match` sur l'octet donne la variante ; l'opérande n'est lue que dans la branche de l'opcode reconnu, ce qui
  réalise l'ordre des étapes 2 et 3 sans code supplémentaire ;
- deux fonctions privées, `one_byte` et `two_bytes`, rendent `Truncated` s'il manque des octets.

Ce qui est à surveiller :

- Les octets de B.3 sont écrits à deux endroits, dans `Instruction::opcode()` et dans `decode_at`. Le compilateur
  n'impose rien au second : une instruction ajoutée à l'énumération mais oubliée ici se décoderait en `BadOpcode`.
  Le test `exactly_43_bytes_are_opcodes_and_each_decodes_to_itself` ferme ce trou : il parcourt les 256 octets,
  exige 43 réussites et vérifie que chaque instruction décodée rend l'octet dont elle vient.
- Le bloc dépasse la taille visée (une quarantaine de lignes) : le tableau compte 43 lignes à lui seul.

Vérifications faites (Rust 1.98.1) :

- `cargo fmt --check` et `cargo clippy --workspace --all-targets --locked -- -D warnings` passent ;
- 27 tests passent, dont le test des 256 octets et l'exemple de documentation (`02 00 43` décodé aux adresses 0, 2
  et 3) ;
- `crates/pbc/tests/decode.rs` couvre les trois fautes et leur ordre : `pc` égal ou supérieur à la longueur (jusqu'à
  `usize::MAX`), octet inconnu en dernière position, et chaque instruction à opérande coupée à chaque longueur
  inférieure à sa taille ;
- chaque adresse de chaque programme du corpus public se décode sans `panic`.

## 4. Ce que nous avons décidé, et pourquoi

Orientation : option A, avec `DecodeError` dans `pbc`, à valider en équipe.

- C'est la lecture directe de A.3 : la fonction ne dépend que de `(code, pc)`, donc un saut au milieu d'une opérande
  n'est pas un cas particulier.
- Les fautes sortent au bon moment sans rien retenir : elles ne sont calculées que pour l'adresse que `pc` atteint.
- Aucune allocation, ce que le sujet exige dans la boucle d'un tour (§3).
- Le décodeur reste utilisable sans la machine, pour un désassembleur ou un vérificateur.
- `DecodeError` n'a que trois variantes : `vm` ne pourra pas recevoir du décodeur une faute qu'il ne produit pas.

## 5. Ce qui nous ferait changer d'avis

- Une mesure (`criterion`) montre que le décodage répété domine le temps d'un tour : une table par octet (option B)
  se justifierait, comme optimisation documentée.
- La conversion de `DecodeError` vers `Fault` doit être écrite dans plus d'une crate.
- La version 2 (H.2) rend le décodage dépendant de ce qui précède, par exemple un préfixe qui modifie l'instruction
  suivante : une fonction de `(code, pc)` seuls ne suffirait plus.
