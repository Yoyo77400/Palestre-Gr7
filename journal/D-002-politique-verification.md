# D-002 : politique de vérification, avec règles anti-panic et version de Rust épinglée

- **Identifiant** : D-002
- **Date** : 2026-11-02 (décision appliquée le 2026-09-19, fiche rédigée après coup)
- **Auteurs** : Yohan
- **Statut** : adoptée
- **Commits concernés** : 2b52973, 27ad046, a2bfd28

## 1. Contexte

Le sujet impose plusieurs interdits, et une partie de la note en dépend :

- invariant 5 : quelle que soit l'entrée, la machine rend une erreur typée, jamais un `panic` ;
- §3 : `unwrap()`, `expect()` et `panic!()` sont strictement interdits dans le moteur et le décodeur, et tolérés
  uniquement dans les tests ;
- §3 : `#![forbid(unsafe_code)]`, et ni `async` ni `tokio` ;
- §5 : `cargo clippy -- -D warnings` et `cargo fmt` doivent être impeccables.

En Rust, un `panic` n'a pas besoin du mot `panic!` : `code[i]` panique si `i` dépasse, et `a + b` panique en cas de
débordement dans une compilation de débogage. La relecture ne suffit donc pas.

L'édition 2024 demande Rust 1.85 ou plus. Sans version commune, deux membres peuvent aussi obtenir des résultats
différents de clippy et de rustfmt.

## 2. Options envisagées

- **Option A** : clippy par défaut et relecture. Cela n'ajoute aucune friction, mais un `v[i]` ou un `unwrap()` passe dès
  que le relecteur le manque.
- **Option B** : interdictions strictes sur tout le workspace, exception pour les tests, vérification automatique à
  chaque push et version de Rust épinglée. Les outils appliquent les interdits, mais écrire `.get(i)` et `wrapping_add`
  est plus long, et le dépôt gagne des fichiers de configuration.
- **Option C** : interdictions limitées à `pbc` et `vm`, les seules crates visées mot pour mot par le §3. La CLI et le
  réseau gardent plus de souplesse, mais `exec` lit des trames hostiles sans protection, et il y a deux niveaux de règles
  à expliquer.

## 3. Ce que l'assistant IA a proposé

Le 2026-09-13, l'assistant a proposé l'option B dans `docs/ARCHITECTURE.md` §4 (document non versionné) :

```toml
[workspace.lints.rust]
unsafe_code = "forbid"
missing_docs = "warn"

[workspace.lints.clippy]
unwrap_used = "deny"
expect_used = "deny"
panic = "deny"
todo = "deny"
unimplemented = "deny"
unreachable = "deny"
indexing_slicing = "deny"          # code[i] peut paniquer → .get(i)
arithmetic_side_effects = "deny"   # a + b panique en debug → wrapping_* / checked_*
```

Il a aussi proposé `#![forbid(unsafe_code)]` en tête de chaque crate, un `clippy.toml` pour l'exception des tests, un
`rust-toolchain.toml` épinglé, puis le workflow GitHub Actions : `fmt`, `clippy`, `test`, et une étape qui échoue si
`cargo tree` contient `tokio`, `futures` ou `async-std`, ou si `crates/` contient `async fn` ou `.await`.

L'assistant a fait trois erreurs :

- il a écrit `[lints] workspace = true` sur une seule ligne, ce qui n'est pas du TOML valide : `cargo build` a échoué avec
  `unexpected key or value, expected newline`, et la forme correcte tient sur deux lignes ;
- il a écrit `allow-*-in-tests` dans l'arborescence du dépôt, sans dire que c'était un raccourci pour quatre options ;
- le 2026-09-19, il a affirmé que les quatre options de `clippy.toml` faisaient l'effet attendu, alors que son essai ne
  le prouvait pas pour l'indexation : il portait sur un tableau de taille fixe avec indice constant, que clippy ne
  signale pas de toute façon. Un nouvel essai a corrigé ce point le 2026-11-02 (voir ci-dessous).

La compréhension était partielle au moment de l'adoption. `#![forbid(unsafe_code)]` était déjà en tête des crates quand
Yohan a demandé à l'assistant ce que faisait cette ligne, et Yohan lui a aussi demandé d'expliquer `rust-toolchain.toml`
et `clippy.toml`.

Vérifié sur un projet d'essai avec clippy 1.98.1 :

- sans `clippy.toml`, `unwrap()`, `expect()` et `panic!()` sont refusés dans un test ; avec le fichier, ils sont acceptés
  (2026-09-19) ;
- `v[0]` sur une tranche reste refusé dans le code normal, avec ou sans le fichier (2026-09-19) ;
- `tranche[i]` dans un test est refusé sans le fichier et accepté avec (2026-11-02) ;
- `a + 1` dans un test n'est pas signalé, avec ou sans le fichier : `arithmetic_side_effects` ne demande donc pas
  d'exception (2026-11-02) ;
- sous Linux (Ubuntu dans WSL), `unwrap()` reste refusé dans un test si le fichier s'appelle `Clippy.toml`, et il est
  accepté s'il s'appelle `clippy.toml` (2026-11-02).

Il reste à vérifier le critère de l'étape 0 de `docs/ROADMAP.md` : une pull request avec un `.unwrap()` dans le code
normal, rejetée sur GitHub.

L'assistant a préparé le texte de cette fiche le 2026-11-02, à partir de l'historique Git et de la conversation. Il reste
à le relire en équipe.

## 4. Ce que nous avons décidé, et pourquoi

L'option B est retenue, avec Rust 1.98.1 épinglé et l'édition 2024.

Raisons techniques :

- Les interdits du sujet deviennent des erreurs de compilation. `indexing_slicing` et `arithmetic_side_effects` vont plus
  loin que le texte du §3, parce qu'ils couvrent aussi les `panic` écrits sans le mot `panic!`.
- `unsafe_code` est en `forbid` et non en `deny`, car `deny` se contourne avec `#[allow(unsafe_code)]`.
- Les règles couvrent tout le workspace, parce que `exec` lit lui aussi des octets hostiles (K.2, K.8).
- La version épinglée donne à tous, GitHub Actions compris, les mêmes résultats de clippy et de rustfmt. Avec
  `-D warnings`, un nouvel avertissement d'une autre version ferait échouer la vérification.
- `missing_docs = "warn"` suffit : `-D warnings` en fait une erreur lors de la vérification, sans bloquer la compilation
  en cours de travail.

Incidents rencontrés :

- Dans 2b52973, une faute de frappe (`chanel` au lieu de `channel`) empêchait d'épingler la version. Corrigé dans 27ad046.
- `cargo build` passait avec un avertissement `missing_docs`, ce qui aurait échoué avec `-D warnings`. Une ligne `//!` a
  été ajoutée en tête de chaque crate.
- Dans 27ad046, il manquait un retour à la ligne final dans quatre `lib.rs`, et `cargo fmt --check` échouait. Corrigé
  dans a2bfd28.
- Le renommage reste ouvert. Le fichier a été commité sous le nom `Clippy.toml`. Malgré son message (« fmt and clippy
  rename »), a2bfd28 ne contient que les `lib.rs`. Au 2026-11-02, le disque contient `clippy.toml` mais Git suit toujours
  `Clippy.toml`, car Git sous Windows ne détecte pas un changement limité à la casse. Sous Linux, où la casse compte,
  clippy ne trouve pas ce fichier : le premier test avec `unwrap()` échouera sur GitHub Actions.

## 5. Ce qui nous ferait changer d'avis

- Plus de cinq `#[allow(clippy::…)]` dans `crates/pbc` et `crates/vm` : les règles produiraient plus de bruit que de
  protection.
- Un test de propriétés ou le fuzzing trouve un `panic` que ces règles n'ont pas signalé : la politique serait
  insuffisante.
- Un benchmark `criterion` montre que les accès vérifiés coûtent plus de 10 % de débit dans la boucle d'exécution : il
  faudrait réétudier la forme de cette boucle, sans recourir à `unsafe`.
- Un membre ne peut pas installer la version épinglée, ou une correction nécessaire n'existe que dans une version plus
  récente.
