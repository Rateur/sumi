---
title: Installer
description: "Installez Sumi depuis le Microsoft Store, ou téléchargez Sumi-setup.exe : gratuit. Pourquoi Windows vous avertit, où cliquer, et comment désinstaller Sumi."
head:
  - tag: title
    content: "Installer Sumi sur Windows 10 et 11"
---

Sumi fonctionne sur Windows 10 et 11, 64 bits.

## Depuis le Microsoft Store

[Installez Sumi depuis le Microsoft Store](https://apps.microsoft.com/detail/9P4NNPQ8RQT4), où elle s'appelle Sumi Island. Microsoft la signe : Windows n'affiche aucun avertissement, et le Store la met à jour.

## Avec Sumi-setup.exe

1. Téléchargez [Sumi-setup.exe](https://github.com/Rateur/sumi/releases/latest/download/Sumi-setup.exe). Si votre navigateur bloque le fichier parce qu'il est peu téléchargé, ouvrez sa liste de téléchargements et choisissez de conserver le fichier.
2. Lancez-le. Windows signale un éditeur inconnu : sélectionnez **Informations complémentaires**, puis **Exécuter quand même**.
3. Ouvrez Sumi depuis le menu Démarrer. L'île apparaît en haut de votre écran principal.

## Le premier lancement

Au premier lancement, l'île dit bonjour et montre le raccourci de la barre de commande. Elle montre ensuite comment ouvrir les réglages, puis l'heure. Un clic dessus passe directement à l'heure. Après 10 secondes au repos, elle se range en un trait fin en haut : posez le curseur dessus et elle revient. Le raccourci reste dans l'info-bulle de l'icône Sumi, dans la zone de notification.

Ensuite, Sumi se lance avec Windows. Pour l'éviter, désactivez **Lancer avec Windows** dans ses [réglages](../settings/). Elle se met à jour toute seule : voir [Mises à jour](../updates/).

:::note[Pourquoi cet avertissement ?]
Sumi-setup.exe n'est pas encore signé, contrairement à la Sumi du Microsoft Store : voir la [politique de signature du code](../code-signing/).
:::

## Quitter

Clic droit sur l'icône Sumi dans la zone de notification, puis **Quitter Sumi**.

## Désinstaller

**Paramètres** › **Applications** › **Applications installées** (sous Windows 10 et la première version de Windows 11 : **Applications et fonctionnalités**) › **Sumi** › **Désinstaller**.

Vos réglages, l'historique du presse-papiers, votre oui à la météo avec sa dernière ville et ce que la barre de commande a appris restent sur le PC. Pour les effacer aussi, cochez **Delete the application data** dans le programme de désinstallation, qui est en anglais.

Vous passez à la Sumi du Microsoft Store, qui s'y appelle Sumi Island ? Désinstallez d'abord celle-ci, sans cocher cette case : une seule tourne à la fois.

## Configuration requise

- Windows 10 ou 11, 64 bits.
- WebView2. Il est intégré à Windows 11 ; sur Windows 10, l'installateur l'ajoute s'il manque.
- Sumi-setup.exe pèse moins de 2 Mo. Sumi utilise le WebView2 intégré à Windows au lieu d'apporter le sien.
