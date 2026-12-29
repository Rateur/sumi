---
title: Confidentialité
description: "Ni compte ni télémétrie. Sumi va en ligne pour les mises à jour, que vous pouvez couper, et pour la météo, après votre accord."
---

Sumi n'a ni compte, ni télémétrie, ni statistiques d'usage. Ce qu'il affiche vient de Windows et reste sur votre PC : le titre, l'artiste et la pochette de la musique, les apps qui utilisent le micro ou la caméra, la batterie de votre PC et de vos appareils Bluetooth, son utilisation, et les températures de sa carte graphique et de ses SSD. Pour la batterie d'une enceinte JBL, Sumi se connecte un instant à votre propre enceinte en Bluetooth LE ; rien ne quitte le PC.

## Le réseau

Sumi fait deux sortes de requêtes, et rien d'autre.

**La météo**, une fois que vous l'autorisez :

- Rien n'est envoyé tant que vous ne demandez pas la météo dans la barre de commande en appuyant sur Entrée. La première fois, la barre dit ce qui sera envoyé et attend votre oui ; Échap vaut non.
- À chaque demande, [Open-Meteo](https://open-meteo.com) reçoit la ville tapée, ses coordonnées et, comme tout site, votre adresse IP, qu'il garde dans ses journaux jusqu'à 90 jours : voir ses [conditions](https://open-meteo.com/en/terms). Jamais votre propre position.
- Votre oui et la dernière ville demandée restent sur ce PC, chiffrés par Windows pour votre compte, jusqu'à ce que vous choisissiez **Oublier la météo** dans le menu de l'icône ou dans les réglages. Les réponses ne sont jamais mises en cache ni écrites sur le disque.

**Les mises à jour**, activées d'office , sauf si Sumi vient du Microsoft Store, qui la met alors à jour:

- Au lancement, et quand vous ouvrez les réglages un jour ou plus après la dernière vérification, Sumi demande sa dernière version à GitHub. GitHub voit votre adresse IP. Installer une mise à jour la télécharge depuis GitHub.
- Désactivez **Vérifier chaque jour** dans les réglages, à la page À propos, et Sumi ne demande que quand vous le faites.

Voir [Météo](../weather/) et [Mises à jour](../updates/).

## Sur votre PC

Rien de ce que l'île affiche n'est écrit dans un journal. Seules trois choses vont dans un fichier, chiffré par Windows pour votre compte : l'historique du presse-papiers une fois que vous l'avez autorisé, votre oui à la météo avec la dernière ville demandée, et ce que la barre de commande apprend de vos habitudes, tant que vous ne le désactivez pas dans les Réglages. Les trois restent sur ce PC, et ni l'historique ni vos habitudes ne sont envoyés nulle part. Voir [Historique du presse-papiers](../clipboard/) et [Vos habitudes](../command-bar/#vos-habitudes). Vos réglages sont un simple fichier qui ne contient que vos choix : voir [Réglages](../settings/). Là, **Masquer lors du partage d'écran** tient l'île hors des partages d'écran, des enregistrements et des captures d'écran. L'écran figé de la capture reste en mémoire, jamais sur le disque, et disparaît dès la fin de la capture. Son texte est lu sur ce PC par Windows. Voir [Capture](../capture/). Les niveaux de batterie sont lus quand Windows dit qu'ils ont changé, et ne sont jamais gardés. Les quelques-uns que Sumi lit lui-même, d'écouteurs Fast Pair, de manettes et de souris Razer, ne passent qu'en Bluetooth, par l'adaptateur Xbox ou par le récepteur USB de la souris, entre l'appareil et votre PC. Les températures sont lues à chaque ouverture de la barre de commande, et une fois par minute tant que l'alerte de surchauffe est activée, et ne sont jamais gardées. L'utilisation est lue quand vous tapez l'un de ses mots, et chaque seconde tant que son panneau est ouvert, et n'est jamais gardée. Voir [Utilisation et températures](../temperatures/).

La barre de commande ouvre l'app ou le site que vous choisissez avec votre question ; Sumi ne l'envoie nulle part, et la liste des apps reste en mémoire. Avec **Chercher dans mes fichiers**, les noms des fichiers et dossiers de votre Bureau, vos Documents, Téléchargements, Images, Musique et Vidéos restent aussi en mémoire : jamais écrits dans un fichier ni dans un journal, jamais envoyés, et oubliés quand vous le désactivez. Sumi ne lit jamais un lecteur réseau, ni l'intérieur de vos fichiers. L'historique du presse-papiers n'ouvre un lien dans votre navigateur, un nouveau message dans votre app de messagerie ou un dossier dans l'Explorateur de fichiers que si vous le choisissez avec Tab et Entrée.

## Ce site

Ce site est hébergé par GitHub Pages, sert ses propres polices et ne charge aucun traceur.
