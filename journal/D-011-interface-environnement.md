# D-011 : l'environnement, un trait à trois questions et une erreur unique `Unavailable`

- **Identifiant** : D-011
- **Date** : 2026-12-20
- **Auteurs** : Yohan
- **Statut** : proposée
- **Commits concernés** : à renseigner au commit de `crates/vm/src/environment.rs`

## 1. Contexte

Trois instructions sortent de la machine : `SENSE k` lit un capteur, `ACT k` tente une action, `RAND` tire une valeur.
K.1 pose le principe : la machine exécute, mais elle « ne détient aucun monde ». Quelqu'un d'autre répond.

Ce « quelqu'un » aura au moins trois formes dans le projet : l'arène (annexe E), qui répond avec son plateau ;
l'exécuteur (annexe K), qui pose la question au client et attend sa réplique ; les tests, qui répondent avec des
valeurs écrites d'avance, comme le font les `answers` du corpus.

Le corpus fixe trois points (cas 032 et `corpus/FORMAT.md`) :

- un `SENSED` porte une valeur **ou** une faute, « que la machine lève » ;
- un second `ACT` lève `AlreadyActed` sans qu'aucun rappel soit posé : le transcript du cas 032 ne contient qu'un
  seul `ACT` ;
- `ACT k` avec `k` hors de `0..=3` lève `BadAction` et « ne produit aucune action » (E.4).

Enfin K.6 : une exécution dont un rappel échoue « produit une fermeture de connexion, pas un résultat ». Un rappel
peut donc échouer d'une façon qui n'est aucune des seize fautes.

## 2. Options envisagées

- **Option A** : un trait `Environment` à trois méthodes, et une erreur unique `Unavailable` définie dans `vm` pour
  « pas de réponse ». Chaque environnement garde pour lui le détail de sa panne. `sense` rend deux `Result`
  emboîtés. L'arène, qui répond toujours, devra quand même traiter un `Err` qu'elle ne produit jamais.
- **Option B** : le même trait avec un type d'erreur associé (`type Error;`), propre à chaque environnement :
  `io::Error` pour l'exécuteur, `Infallible` pour l'arène. Le détail de la panne traverse la machine, et le cas
  impossible de l'arène disparaît du code. Mais les types associés et `Infallible` sont à expliquer au clavier, et
  la fonction du tour devient générique sur une erreur en plus de l'environnement.
- **Option C** : pas de trait. La machine s'arrête quand elle a besoin du monde et rend une demande (`Sense(k)`,
  `Act(..)`, `Rand`) ; l'appelant la relance avec la réponse. Aucune entrée-sortie ne se fait pendant un appel à la
  machine, et cela ressemble à l'état `Executing` de K.4. Mais rien n'empêche de répondre à un `Sense` par un
  tirage : il faudrait le contrôler à l'exécution.

## 3. Ce que l'assistant IA a proposé

`docs/ARCHITECTURE.md` (document non versionné, septembre) proposait l'option B, avec `type Error` et `Infallible`
pour l'arène. Le 2026-12-20, à la demande de Yohan, l'assistant (Claude) a écrit l'option A dans
`crates/vm/src/environment.rs`, et a signalé l'écart :

- `enum Action { Move, Take, Drop, Eat }` et `Action::from_code(k)`, qui rend `None` hors de `0..=3` ;
- `struct Unavailable`, sans champ ;
- `trait Environment` avec `sense`, `act` et `rand`, toutes en `&mut self`.

Ce qui est à surveiller :

- `sense` rend `Result<Result<i64, Fault>, Unavailable>`. Les trois issues se lisent `Ok(Ok(v))`, `Ok(Err(faute))`
  et `Err(Unavailable)`. C'est exact mais dense : à écrire en trois branches de `match`, jamais en `??`.
- `Unavailable` ne dit pas pourquoi. L'exécuteur devra garder l'erreur d'entrée-sortie de son côté pour choisir
  entre un `ERROR` et une fermeture sèche (K.8).
- Le trait n'a encore aucune implémentation dans le dépôt, seulement celle de l'exemple de documentation. Sa forme
  sera jugée au cycle d'exécution, puis par l'arène et l'exécuteur.
- Le document d'architecture faisait restaurer la mémoire par la machine après une faute. `corpus/FORMAT.md` dit le
  contraire : « la restauration de E.2 n'est pas le fait de la machine ». Ce point n'est pas tranché ici.

Vérifications faites (Rust 1.98.1) :

- `cargo fmt --check` et clippy avec `-D warnings` sur tout le workspace passent ;
- 49 tests passent : les quatre codes de E.4, les 252 autres codes refusés, et l'exemple de documentation, qui
  écrit un environnement complet et vérifie les deux premières issues de `sense`.

## 4. Ce que nous avons décidé, et pourquoi

Orientation : option A, à valider en équipe.

- La signature de chaque méthode fixe le type de la réponse : on ne peut pas répondre à un capteur par un booléen.
  C'est ce que l'option C perd.
- La machine ne dépend que d'un trait défini chez elle : `vm` reste sans réseau, sans monde et sans `serde`
  (D-001).
- Les états impossibles ne s'écrivent pas : `act` ne peut pas rendre de faute, puisque `ACTED` n'en porte pas, et
  une action inconnue n'atteint jamais l'environnement, puisque `Action` n'a que quatre variantes.
- Une seule erreur, sans paramètre de type : le trait s'explique en une minute. C'est le critère du §3 du sujet, le
  choix simple qu'on maîtrise.

## 5. Ce qui nous ferait changer d'avis

- L'exécuteur a besoin, pour répondre correctement au client, d'une information que `Unavailable` a fait
  disparaître et qu'il ne peut pas garder de son côté.
- Le `Err(Unavailable)` que l'arène ne produit jamais remonte dans plus de deux fonctions : l'option B et son
  `Infallible` coûteraient moins que ce bruit.
- Le serveur concurrent (bonus) ne peut pas bloquer un thread dans `sense` en attendant un client lent : l'option C
  deviendrait nécessaire.
