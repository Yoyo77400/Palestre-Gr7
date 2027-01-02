# D-021 : `palestre exec` en TCP, un client à la fois, des sessions numérotées

- **Identifiant** : D-021
- **Date** : 2027-01-02
- **Auteurs** : Ethan
- **Statut** : proposée
- **Commits concernés** : les commits de la branche `feature/exec`

## 1. Contexte

L'annexe K demande un serveur qui exécute un programme pour un client. Le serveur a la machine mais pas de monde : quand
le programme fait `SENSE`, `ACT` ou `RAND`, il pose la question au client et attend sa réponse.

Trois points sont laissés à notre choix : le transport (K.0), la forme de l'identifiant de session (K.4) et le nombre
de clients servis en même temps (§3 du sujet).

La machine doit aussi fournir ce qui manque au message `RESULT` : l'action tentée et la mémoire entière.

## 2. Options envisagées

Le transport :

- **Option A** : TCP (`--listen`). Chaque trame annonce sa longueur, donc on sait combien lire et on refuse une trame
  trop grosse avant d'allouer. Cela marche aussi sous Windows, mais il faut écrire le cadrage binaire.
- **Option B** : deux fichiers (`--in` et `--out`). Les messages se lisent à l'oeil, mais il faut des tubes nommés, donc
  WSL sous Windows, et ouvrir les deux fichiers dans le bon ordre pour ne pas bloquer.

L'identifiant de session :

- **Option C** : un numéro, `"1"`, `"2"`, etc. Simple à produire et à lire.
- **Option D** : l'empreinte SHA-256 du programme. Deux envois du même programme donnent la même session, mais il faut
  alors gérer ce doublon.

Les clients :

- **Option E** : un client à la fois. Pas de thread, mais un client lent fait attendre les autres.
- **Option F** : un thread par client. Personne n'attend, mais c'est un bonus et il faut savoir le justifier.

L'action tentée :

- **Option G** : la ranger dans la machine et la lire avec `Machine::act()`, comme `Machine::trace()`.
- **Option H** : ajouter un champ à `Outcome`. Tout est au même endroit, mais chaque test qui écrit un `Outcome` doit
  changer.

## 3. Ce que l'assistant IA a proposé

L'assistant IA a proposé les options A, C, E et G, et un découpage en petites étapes : compléter la machine, lire les
trames, décrire les messages, gérer la connexion, brancher les rappels, gérer les erreurs, ajouter la commande.

Ce qui est à surveiller :

- le client répond à travers `Environment` (D-011), et `Unavailable` ne dit pas pourquoi il a échoué. L'exécuteur devra
  garder la raison de son côté pour choisir entre un `ERROR` et une simple fermeture ;
- le budget arrive dans un message JSON : lu comme un `u16`, un budget de 70000 donnerait `bad_frame` au lieu de
  `bad_budget`.

Cette fiche précède le code : rien n'est encore vérifié.

## 4. Ce que nous avons décidé, et pourquoi

Orientation : options A, C, E et G, à valider en équipe.

- TCP marche sur toutes nos machines, sans tube nommé.
- Un numéro suffit : le client n'a pas le droit d'interpréter l'identifiant.
- Un serveur séquentiel est conforme, et il n'y a aucun état partagé à protéger.
- `Machine::act()` suit un modèle qui existe déjà dans le code, et ne casse aucun test.

## 5. Ce qui nous ferait changer d'avis

- Le jury ou un autre groupe ne peut tester que par fichiers : il faudrait ajouter `--in` et `--out`.
- Un client lent bloque la séance d'interopérabilité : on passerait à un thread par client.
