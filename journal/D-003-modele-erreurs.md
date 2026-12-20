# D-003 : modèle d'erreurs, `BadHeader` séparé des fautes d'exécution

- **Identifiant** : D-003
- **Date** : 2026-11-02
- **Auteurs** : Yohan
- **Statut** : proposée
- **Commits concernés** : b7944aa (`LoadError`) ; le commit de `crates/vm/src/fault.rs` reste à renseigner

## 1. Contexte

La spécification 1.9.0 liste exactement seize fautes (B.5), dont les chaînes sont normatives. Elle en distingue une :

- A.2 : toute violation du format « produit `Fault::BadHeader` » ;
- B.5 : « `BadHeader` fait exception : c'est une **erreur de chargement**, levée avant que l'exécution ne commence. Elle
  n'apparaît jamais dans les fautes d'un tour en cours » ;
- K.3 : un `SENSED` qui nomme une faute de chargement « est refusé comme `bad_frame` ».

D-001 ajoute une contrainte : `vm` dépend de `pbc`, donc `pbc` ne peut pas utiliser un type défini dans `vm`. Or c'est le
chargeur, dans `pbc`, qui produit `BadHeader`.

La grille demande aussi que « les états invalides [soient] inreprésentables » (§5). Il faut donc choisir entre un seul
type pour les seize fautes et deux types qui suivent la frontière entre le chargement et l'exécution.

## 2. Options envisagées

- **Option A** : un seul enum `Fault` à seize variantes, placé dans `pbc` pour que `vm` y accède. Il suit le texte de la
  spécification, avec une seule table de chaînes et un seul `match`. Mais le chargeur pourrait renvoyer `StackOverflow`
  et un tour pourrait renvoyer `BadHeader` : ces états impossibles compilent, et le refus du `SENSED` doit être écrit à
  la main. De plus, `pbc` hérite d'un type qui parle de pile et de gaz.
- **Option B** : `pbc::LoadError` pour le chargement et `vm::Fault` à quinze variantes pour l'exécution. Le type interdit
  `BadHeader` pendant un tour, et le refus du `SENSED` découle de l'absence de cette chaîne dans `Fault`. Mais les seize
  chaînes sont réparties sur deux types, et le code ne reprend pas mot pour mot `Fault::BadHeader`, ce qu'il faudra
  savoir justifier.

## 3. Ce que l'assistant IA a proposé

L'assistant a proposé l'option B dans `docs/ARCHITECTURE.md` §3.2 (document non versionné), le 2026-09-13 :

> `enum Fault` — les **15** fautes d'exécution ; `const fn name(self) -> &'static str` (chaînes exactes B.5). `BadHeader`
> est porté par `pbc::LoadError` : il ne peut **pas** apparaître pendant un tour (B.5), c'est garanti par le type.

Et au §3.1 :

> `LoadError` peut détailler la cause (`BadMagic`, `TrailingBytes`…) pour le diagnostic, mais son nom observable est
> **toujours** `"BadHeader"` (A.2).

Il a aussi proposé `pbc::DecodeError::{PcOutOfRange, BadOpcode, Truncated}` pour les étapes 1 à 3 de B.2. Ces trois noms
existent donc à la fois dans `pbc` et dans `vm::Fault`, ce qui impose une conversion entre les deux.

La proposition avait été faite sur la spécification 1.8.0. Une lecture de la 1.9.0 le 2026-11-02 confirme que la liste
reste close à seize fautes et que les instructions `LOAD k` et `STORE k` ajoutées n'en créent aucune. K.3 parle désormais
d'une faute de chargement « telle `BadHeader` ».

Il n'existe encore ni code ni test : `crates/vm/src/fault.rs` ne contient que son commentaire de tête, et le module n'est
pas déclaré dans `crates/vm/src/lib.rs`.

L'assistant a préparé le texte de cette fiche le 2026-11-02. Il reste à le relire en équipe.

**Suite du 2026-12-20.** Le code existe maintenant, écrit par l'assistant à la demande de Yohan :

- `crates/vm/src/fault.rs` : `enum Fault` à quinze variantes, dans l'ordre de B.5, et `name()` qui rend la chaîne
  exacte par un `match` exhaustif ;
- le test `load_error_and_fault_together_name_the_sixteen_faults_of_b5` recopie la liste de B.5 et la compare, dans
  l'ordre, à `LoadError::name()` suivi des quinze `Fault::name()` : c'est le test croisé annoncé en section 4 ;
- `pbc::DecodeError` existe depuis D-006. Sa conversion vers `Fault` n'est pas encore écrite : elle viendra avec le
  cycle d'exécution, là où elle sert. Elle a été écrite le même jour avec le cycle (`impl From<DecodeError> for
  Fault`, D-012).

Ce qui est à surveiller : `Fault::Truncated` (opérande coupée pendant un tour) et `LoadError::Truncated` (fichier
coupé, nommé `BadHeader`) portent le même nom de variante dans deux types. Ils ne peuvent pas se confondre à la
compilation, mais ils se confondent facilement à l'oral.

Vérifications faites (Rust 1.98.1) : `cargo fmt --check`, clippy avec `-D warnings` sur tout le workspace et les
32 tests passent.

## 4. Ce que nous avons décidé, et pourquoi

L'équipe n'a pas encore validé cette décision. L'orientation est l'option B, celle que suit `docs/ROADMAP.md`. La fiche
passera à `adoptée` quand `fault.rs` et ses tests seront commités.

Raisons techniques de cette orientation :

- Le compilateur exclut un état que la spécification déclare impossible : une signature `run_turn` qui rend un
  `Option<Fault>` ne peut pas contenir `BadHeader`, et il n'y a rien à tester à l'exécution.
- La frontière suit D-001 : `pbc` n'a pas à connaître la pile ou le gaz.
- Le refus de K.3 devient automatique : la chaîne `"BadHeader"` n'étant pas une `Fault`, sa lecture dans un `SENSED`
  échoue, et cet échec donne `bad_frame`.

En contrepartie, un seul test doit vérifier les seize chaînes exactes, en croisant `LoadError` et `Fault`.

## 5. Ce qui nous ferait changer d'avis

- Un troisième type « n'importe quelle faute » devient nécessaire pour afficher ou sérialiser un résultat : la
  séparation coûterait plus qu'elle ne protège.
- Les conversions entre `DecodeError`, `LoadError` et `Fault` se multiplient au point d'apparaître dans plus de deux
  crates.
- La version 2 de la spécification (H.2) ajoute une faute qui peut survenir à la fois au chargement et à l'exécution :
  la frontière entre les deux types ne tiendrait plus.
- Le corpus de tests attend un `BadHeader` à un endroit où nos types ne permettent pas de le produire directement.
