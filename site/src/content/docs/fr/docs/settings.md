---
title: Réglages
description: Choisissez la langue, l'écran, ce qui se range seul, le carillon du minuteur, les alertes de batterie et de surchauffe et les raccourcis. Chaque choix s'applique tout de suite.
---

Chaque changement s'applique tout de suite. Il n'y a pas de bouton Enregistrer.

Les pages sont des icônes dans une pilule en haut ; la page ouverte dit son nom. Posez le curseur sur une autre icône pour voir le nom de sa page. Sous la pilule, l'île montre ce que change la page, et bouge quand vous le changez.

## Les ouvrir

- Faites un clic droit sur l'île et choisissez **Réglages**.
- Faites un clic droit sur l'icône de Sumi, près de l'horloge, et choisissez **Réglages**.
- Tapez `réglages` dans la barre de commande et appuyez sur Entrée. Tab passe plutôt à l'app Paramètres de Windows.
- Appuyez sur `Ctrl+,` dans la barre de commande, ou dans un panneau ouvert depuis la barre.

## Général

- **Lancer avec Windows** : activé dès le premier lancement, pour que Sumi démarre quand vous ouvrez votre session. Les **Applications de démarrage** du Gestionnaire des tâches peuvent aussi le désactiver, et l'interrupteur s'affiche alors désactivé. L'activer ici le réactive dans le Gestionnaire des tâches, sauf pour la Sumi du Microsoft Store : Windows veut alors qu'on le réactive dans le Gestionnaire des tâches.
- **Langue** : Système, English ou Français. Système suit la langue d'affichage de Windows. L'île, le menu de l'icône et cette fenêtre la suivent.
- **Écran** : cliquez dans le plan sur l'écran où vous voulez l'île, ou choisissez-le par son nom et sa taille. Le plan montre vos écrans comme Windows les dispose, leurs barres des tâches, et où se trouve l'île. Par défaut, et quand vous choisissez à nouveau l'écran principal, l'île suit votre écran principal. Quand l'écran choisi est débranché, l'île passe sur l'écran principal. Elle y revient dès qu'il est rebranché. Avec un seul écran, il n'y a rien à choisir.
- **Masquer lors du partage d'écran** : désactivé par défaut. Activé, l'île n'apparaît ni dans les partages d'écran, ni dans les enregistrements, ni sur les captures d'écran, dans Teams, Discord, OBS ou l'Outil Capture. Vous la voyez toujours.

## Activités

Pour la musique, un minuteur en cours et l'heure, choisissez **Reste visible** ou **Se range seule**. Ce qui se range seul part dans le trait après 10 secondes au repos. Ce qui reste visible fait revenir l'île rangée quand il commence. Voir [Ranger l'île](../tuck/).

Un appel, le point du micro ou de la caméra et un minuteur qui sonne restent toujours visibles.

- **Carillon à la fin d'un minuteur** : activé par défaut. Désactivé, un minuteur qui se termine s'affiche quand même, sans son. Voir [Minuteurs](../timers/).
- **Alerte de batterie faible** : à 20 %, 15 % ou 10 %, pour le PC et les appareils Bluetooth. 20 % par défaut. Voir [Batterie](../battery/).
- **Alerte de surchauffe** : activée par défaut, pour la carte graphique et les SSD. Tant qu'elle est activée, Sumi lit leurs températures une fois par minute ; désactivée, il ne les lit que quand vous les demandez. Voir [Utilisation et températures](../temperatures/).
- **Alerter à** : **Recommandé**, par défaut, prend la limite que donne chaque pièce, ou 85 °C pour une carte graphique et 70 °C pour un SSD qui n'en donne pas. Ou choisissez 70, 80 ou 90 °C pour toutes les pièces. Affiché tant que l'alerte est activée.

## Barre de commande

Changez le raccourci de la barre de commande, de l'historique du presse-papiers, de la capture et de la liste de toutes les actions. Cliquez sur un raccourci, puis appuyez sur les nouvelles touches : Ctrl, Alt ou Win, puis une lettre, un chiffre, F1 à F12 ou Espace. Échap annule. Si une autre app utilise déjà ces touches, la fenêtre l'indique et garde l'ancien raccourci.

**Apprendre de vos habitudes** met en premier ce que vous choisissez pour une ligne, et propose ce que vous utilisez à cette heure-ci quand la barre est vide. Il est activé d'office. Désactivé, ce que la barre a appris est effacé. Voir [Vos habitudes](../command-bar/#vos-habitudes).

**Chercher dans mes fichiers** permet à la barre de trouver fichiers et dossiers par leur nom : `f rapport`, `dossier Projets`. Il est désactivé d'office. Activé, Sumi lit une fois, en tâche de fond, les noms de votre Bureau, vos Documents, Téléchargements, Images, Musique et Vidéos, et Windows lui dit quand ils changent. Les noms restent en mémoire, jamais dans un fichier. Désactivé, ils sont oubliés. Voir [Barre de commande](../command-bar/).

## Presse-papiers

- **Mettre en pause** et **Effacer** font comme le menu de l'icône. Voir [Historique du presse-papiers](../clipboard/).
- **Format des couleurs** : HEX, RGB ou HSL, pour une couleur cliquée pendant une [capture](../capture/). HEX par défaut.

## Météo

**Oublier** efface votre accord et la dernière ville demandée, comme **Oublier la météo** dans le menu de l'icône. Voir [Météo](../weather/).

## Nouveautés

La page montre ce qu'apporte la version, chaque nouveauté avec son aperçu sur l'île, puis les quatre raccourcis avec leurs touches. **Essayer** ouvre la barre de commande, l'historique du presse-papiers, la capture ou la liste de toutes les actions, comme son raccourci. Après une mise à jour, l'île annonce les nouveautés une fois : cliquez dessus pour ouvrir cette page.

## À propos

La version, le code source et un rapport de bug sur GitHub. **Mises à jour** dit si Sumi est à jour, avec **Rechercher**, ou **Installer** quand une nouvelle version est prête. **Vérifier chaque jour**, activé d'office, laisse Sumi demander à GitHub au lancement, et à l'ouverture des réglages un jour ou plus après la dernière vérification. La Sumi du Microsoft Store n'a ni l'un ni l'autre : le Store la met à jour. Voir [Mises à jour](../updates/). **Réinitialiser** remet chaque choix comme à l'installation, Lancer avec Windows compris. Pendant 6 secondes, **Annuler** dans le message en bas ramène les vôtres.

## Où ils sont gardés

Vos choix sont dans `settings.json`, dans le dossier de données de Sumi : `%APPDATA%\io.github.rateur.sumi`. C'est du texte brut, qui ne contient rien d'autre. Ce qu'apprend la barre de commande de vos habitudes est dans un fichier à part, `habits`, dans `%LOCALAPPDATA%\io.github.rateur.sumi`, chiffré par Windows pour votre compte. L'écran choisi y est gardé par son identifiant Windows, qui nomme le modèle de l'écran. Si le fichier est abîmé, Sumi prend les valeurs par défaut. Lancer avec Windows est une valeur dans la clé `Run` de votre compte, que la désinstallation de Sumi efface. Pour la Sumi du Microsoft Store, Windows garde tout cela avec l'app et l'efface à la désinstallation.

## Limites

- **Masquer lors du partage d'écran** tient l'île hors de ce que Windows capture. Une caméra ou une carte d'acquisition voit toujours votre écran.
