# D-010 : la trace du tour, un `Vec` dont la place est réservée une fois pour le budget

- **Identifiant** : D-010
- **Date** : 2026-12-20
- **Auteurs** : Yohan
- **Statut** : proposée
- **Commits concernés** : à renseigner au commit de `crates/vm/src/trace.rs`

## 1. Contexte

`TRACE` (`0xF0`) dépile une valeur et l'ajoute à la trace du tour. La trace figure dans le `RESULT` (K.3) et n'est pas
annulée par une faute (E.2).

B.3 en donne la borne : `TRACE` coûte 1, donc un tour de budget `b` produit au plus `b` entrées, soit 65 535 au
maximum. Le texte en tire la conséquence : « le tampon de trace est dimensionné une fois pour le budget de la partie,
jamais pendant le tour ». C'est ce qui rend tenable la règle du sujet, aucune allocation dans la boucle d'un tour (§3).

Contrairement aux piles (D-008), dépasser la trace n'est pas une faute : la liste de B.5 n'en prévoit aucune. Il n'y
a donc pas de borne à contrôler à chaque ajout, seulement une place à prévoir.

## 2. Options envisagées

- **Option A** : un `Vec<i64>` créé avec `Vec::with_capacity(budget)`, vidé par `clear()` entre deux tours. La place
  est proportionnelle au budget (8 000 octets pour 1000). Rien dans le type n'empêche un `push` au-delà de la
  capacité, qui réallouerait : la règle tient à ce que la trace soit créée pour le bon budget.
- **Option B** : un tableau fixe de 65 535 `i64`, comme les piles. La règle serait dans le type. Mais cela fait
  524 280 octets par machine quel que soit le budget, à placer sur le tas pour ne pas risquer la pile native, et
  l'ajout par `.get_mut(len)` aurait une branche « plein » sans faute à rendre.
- **Option C** : pas de tampon, la machine rend chaque valeur tracée à l'appelant par un rappel, comme `SENSE`.
  Aucune mémoire à prévoir, mais la trace est un champ du `RESULT`, pas un rappel de l'annexe K : il faudrait la
  reconstituer ailleurs.

## 3. Ce que l'assistant IA a proposé

`docs/ARCHITECTURE.md` (document non versionné) parlait d'une « trace préallouée » dans les tampons du tour. Le
2026-12-20, à la demande de Yohan, l'assistant (Claude) a écrit `crates/vm/src/trace.rs` selon l'option A :

- `Trace::for_budget(gas_budget: u16)` réserve la place, une fois ;
- `push` ajoute une valeur, `values` rend la tranche dans l'ordre, `clear` vide en gardant la place.

Ce qui est à surveiller :

- C'est le contraire de D-008, où le `Vec` a été écarté pour la pile parce que la règle « aucune allocation » aurait
  tenu à un contrôle et non au type. Ici elle tient à un fait extérieur au type : la trace doit avoir été créée pour
  un budget au moins égal à celui du tour. Si ce n'est pas le cas, le résultat reste juste (le `Vec` grandit), mais
  la règle du sujet est violée en silence.
- Ce lien entre la trace et le budget n'existe pas encore dans le code : il faudra que le cycle d'exécution crée la
  trace et connaisse le budget au même endroit.
- `push` ne rend pas de `Result`. Une variante qui refuserait d'écrire au-delà de la capacité devrait rendre une
  faute, et aucune des seize ne convient.

Vérifications faites (Rust 1.98.1) :

- `cargo fmt --check` et clippy avec `-D warnings` sur tout le workspace passent ;
- 46 tests passent, dont trois pour la trace. `a_full_budget_of_entries_never_reallocates` crée une trace pour le
  budget maximal, y ajoute 65 535 valeurs et vérifie que l'adresse du tampon n'a pas changé ;
  `clear_empties_the_trace_and_keeps_its_room` vérifie la même chose après un `clear`.

## 4. Ce que nous avons décidé, et pourquoi

Orientation : option A, à valider en équipe.

- C'est ce que décrit B.3 : un tampon dimensionné pour le budget, une fois.
- La place suit le budget réel au lieu du maximum absolu : 8 000 octets au budget usuel, contre plus de 500 000.
- Si la trace est mal dimensionnée, on perd la garantie d'allocation mais pas la conformité : le `RESULT` reste
  celui qu'attend la spécification. L'option B échouerait dans l'autre sens.
- Les tests regardent l'adresse du tampon : c'est une preuve directe qu'aucune réallocation n'a eu lieu.

## 5. Ce qui nous ferait changer d'avis

- Le cycle d'exécution ne parvient pas à garantir simplement que la trace est créée pour le budget du tour.
- Un test ou une mesure montre une réallocation pendant un tour.
- La version 2 (H.2) fait passer le coût de `TRACE` à 0 : le budget ne bornerait plus la trace, et il faudrait une
  borne propre, donc sans doute une faute.
