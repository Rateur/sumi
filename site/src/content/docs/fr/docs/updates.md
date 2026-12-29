---
title: Mises à jour
description: Comment Sumi trouve une nouvelle version, la vérifie et l'installe toute seule.
---

Sumi se met à jour toute seule. Quand une nouvelle version sort, l'île le dit une fois : **Sumi 0.15 est là : cliquez pour l'installer.** Cliquez dessus, et Sumi télécharge la mise à jour, la vérifie, l'installe et redémarre. Rien à télécharger à la main, et pas de droits d'administrateur.

## Quand elle vérifie

Au lancement, et quand vous ouvrez les réglages un jour ou plus après la dernière vérification. Rien ne tourne entre les deux. Vous pouvez aussi vérifier à tout moment :

- Tapez `mises à jour` dans la barre de commande, ou choisissez **Mises à jour** dans la liste de toutes les actions (`Win+Alt+A`).
- Dans les [réglages](../settings/), à la page À propos, choisissez **Rechercher**.

Pour arrêter ces vérifications, désactivez **Vérifier chaque jour** à la page À propos. Sumi ne vérifie alors que quand vous le demandez.

## Depuis le Microsoft Store

Le Store met à jour la Sumi qu'il a installée, et Windows la relance. Cette Sumi ne demande jamais rien à GitHub, et sa page À propos n'a pas de vérification à désactiver. Le reste de cette page concerne Sumi-setup.exe.

## Ce que montre l'île

- **Sumi 0.15 est là : cliquez pour l'installer.**, une fois, quand rien d'autre n'occupe l'île : ni barre de commande, ni panneau, ni capture, ni appel, ni minuteur. Rangée, l'île revient pour la dire. Si vous la manquez, la page À propos et la barre de commande proposent toujours la mise à jour.
- **Mise à jour… 42 %** pendant le téléchargement.
- Puis Sumi se ferme, l'installateur tourne sans fenêtre, pour votre compte Windows seulement, et Sumi redémarre quelques secondes plus tard. L'île annonce alors les nouveautés, une fois.
- **Échec de la mise à jour** si le téléchargement ou sa vérification échoue. Sumi reste comme avant.

Un minuteur en cours s'arrête quand Sumi redémarre : laissez-le finir d'abord.

## Comment elle reste sûre

- Chaque version est construite à partir du code public de ce dépôt par son workflow de publication sur GitHub, avec une attestation de build : voir la [politique de signature du code](../code-signing/).
- Chaque mise à jour est signée avec la clé de Sumi, un secret que seul le workflow de publication lit. Avant de lancer quoi que ce soit, Sumi vérifie le téléchargement avec la clé publique qu'elle contient. Un fichier qui ne correspond pas est refusé, d'où qu'il vienne.
- L'installateur n'est pas encore signé pour Windows, mais un fichier que Sumi télécharge elle-même ne déclenche pas l'avertissement de SmartScreen.

## Ce que voit GitHub

Chaque vérification demande à GitHub la dernière version, dans un petit fichier, `latest.json`. GitHub voit votre adresse IP, comme pour tout téléchargement : voir sa [déclaration de confidentialité](https://docs.github.com/fr/site-policy/privacy-policies/github-general-privacy-statement). Rien d'autre n'est envoyé. Voir [Confidentialité](../privacy/).

## Avant la 0.14

Sumi 0.13 et les versions d'avant ne se mettent pas à jour toutes seules : téléchargez la dernière version une fois depuis la [page d'installation](../install/). À partir de la 0.14, Sumi se met à jour toute seule.
