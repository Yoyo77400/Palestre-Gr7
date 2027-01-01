# Palestre, groupe 7

Une machine virtuelle déterministe qui exécute du bytecode `PBC v1`, et une arène où deux robots s'affrontent.

## Lancer le match de démonstration

```sh
cargo run -p palestre -- match agents/collector.pbc agents/idler.pbc
```

Chaque ligne montre un tour : la position, l'énergie et la ressource portée par chaque robot. La dernière ligne donne
le gagnant.

- `agents/collector.pbc` ramasse la ressource de sa case s'il y en a, sinon va à l'est ;
- `agents/idler.pbc` ne fait rien.

## Lancer les tests

```sh
cargo test --workspace
```

## Organisation

| Dossier           | Rôle                                                  |
|-------------------|-------------------------------------------------------|
| `crates/pbc`      | lire et vérifier un fichier `.pbc`                    |
| `crates/vm`       | la machine : pile, mémoire, gaz, sauts, fautes        |
| `crates/arena`    | le plateau, les robots, les règles et la boucle du match |
| `crates/palestre` | la ligne de commande                                  |
| `crates/exec`     | le protocole de l'annexe K, pas encore écrit          |
| `journal`         | les décisions d'architecture                          |

## Ce qui manque encore

- `JMPX`, `CALL`, `CALLX` et `RETURN` rendent `BadOpcode` ;
- `palestre exec` n'existe pas encore ;
- dans l'arène, `RAND` répond toujours `0`.