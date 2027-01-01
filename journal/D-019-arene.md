# D-019 : l'arène, `me` et `other`, et une copie du monde à chaque tour

- **Identifiant** : D-019
- **Date** : 2027-01-01
- **Auteurs** : Guillaume
- **Statut** : proposée
- **Commits concernés** : les commits `arena : ...` de la branche `feature/arena`

## 1. Contexte

La machine ne connaît pas la grille (D-011). Il faut un plateau, deux robots, des réponses à `SENSE` et `ACT`, et une
boucle qui fait jouer chacun à son tour (annexe E).

Deux questions : comment désigner le robot qui joue, et comment annuler son tour quand il fait une faute (E.2).

## 2. Options envisagées

Le robot qui joue :

- **Option A** : `World` a deux champs, `me` et `other`, échangés par `swap` entre deux tours. Les capteurs et les
  actions se lisent comme la spécification, mais le monde se limite à deux robots.
- **Option B** : une liste de robots et l'index de celui qui joue. Plus de deux robots seraient possibles, mais chaque
  accès peut échouer et doit être vérifié.

L'annulation :

- **Option C** : copier le monde et la mémoire avant le tour, et remettre la copie en cas de faute. Simple, mais le
  plateau entier est copié à chaque tour.
- **Option D** : noter chaque changement pour le défaire. Rien n'est copié, mais un oubli laisserait un tour à moitié
  annulé.

## 3. Ce que l'assistant IA a proposé

L'assistant (Claude) a proposé les options A et C, le découpage en `agent`, `board`, `world` et `game`, et le code avec
ses tests, que j'ai repris dans le projet. Il a aussi déplacé lui-même la fonction `go`, que j'avais mise dans le
mauvais bloc `impl`.

Ce qui est à surveiller :

- `RAND` répond toujours `0` dans l'arène : il n'y a pas encore de hasard.
- Le gain de `EAT` (10) et le budget de gaz (1000) sont écrits en dur, avec les valeurs par défaut de la spécification.
- La copie du monde se fait hors de la boucle d'exécution de la machine, qui n'alloue toujours rien.

Vérifications faites (Rust 1.98.1) :

- `cargo fmt --check` et clippy avec `-D warnings` sur tout le workspace passent ;
- 125 tests passent, dont seize dans `arena` ;
- un robot qui ramasse bat un robot immobile, et un robot qui fait une faute voit son déplacement annulé.

## 4. Ce que nous avons décidé, et pourquoi

Orientation : options A et C, à valider en équipe.

On copie le monde avant chaque tour, parce que si le robot fait une faute, on doit annuler tout son tour. Remettre la
copie est plus sûr que défaire chaque changement : on ne peut rien oublier. (oublier un changement ferait garder un avantagge)
