<div align="center">
  <img src="../../.github/assets/logo.svg" width="112" height="112" alt="">
  <h1>Sumi</h1>
  <p>Une île gratuite et open source en haut de votre écran Windows.</p>
  <p>
    <a href="https://github.com/Rateur/sumi/releases/latest"><img alt="Dernière version" src="https://img.shields.io/github/v/release/Rateur/sumi?style=flat-square&color=0B0B0F"></a>
    <a href="https://github.com/Rateur/sumi/actions/workflows/ci.yml"><img alt="CI" src="https://img.shields.io/github/actions/workflow/status/Rateur/sumi/ci.yml?branch=dev&style=flat-square&label=CI"></a>
    <img alt="Windows 10 et 11" src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?style=flat-square">
    <a href="../../LICENSE"><img alt="Licence MIT" src="https://img.shields.io/github/license/Rateur/sumi?style=flat-square&color=8B5CF6"></a>
  </p>
  <p><a href="../../README.md">English</a> · <b>Français</b></p>
</div>

![Sumi en haut de l'écran : l'heure, la date sous le curseur, une chanson et son lecteur avec le volume, la chanson en pause dans la bulle et un clic qui la relance, le disque du micro et sa carte, la barre de commande qui lance un minuteur, l'île balayée vers le haut en un trait et ramenée, le panneau des batteries puis celui des températures et de l'utilisation depuis la barre de commande, l'historique du presse-papiers avec une couleur passée en RGB avec Tab et collée, 12*7 tapé dans la barre de commande et sa réponse copiée, 84 en très gros, les réglages depuis la barre de commande, puis github.com et la page Bluetooth des Paramètres ouverts depuis elle, Win+Alt+A qui liste toutes les actions, puis une nouvelle version proposée sur l'île et installée d'un clic](../../.github/assets/demo.gif)

Sumi affiche une petite pilule noire en haut de l'écran. Elle donne l'heure, puis change quand il se passe quelque chose : une chanson démarre, une app allume votre micro, un minuteur se termine. Un clic dessus affiche les commandes.

> [!NOTE]
> La version 1.0.0 affiche l'heure, ajoute la date quand le curseur se pose dessus, s'ouvre en panneau au clic, se masque quand un jeu ou une vidéo est en plein écran, affiche votre musique avec ses commandes et le volume, met un point à côté de l'île quand une app utilise votre micro ou votre caméra, ouvre une barre de commande pour un minuteur, un calcul, une conversion, une app, un site, un dossier ou un fichier, une page des Paramètres de Windows, la météo ou une question, qui apprend vos habitudes, trouve vos fichiers par leur nom et liste toutes les actions avec `Win+Alt+A`, se range en un trait en haut quand vous la balayez ou la laissez au repos, donne la batterie de votre PC et de vos appareils, même celle que Windows ne montre pas, affiche l'utilisation et les températures de votre PC, avec une alerte quand une pièce chauffe trop, ouvre l'historique du presse-papiers dans la barre de commande, et copie une couleur, un texte ou un code QR depuis l'écran. Dans ses réglages, dessinés à l'encre de Sumi, vous choisissez l'écran où elle se trouve, la langue, les raccourcis et ce qui se range seul, vous la gardez hors des partages d'écran, et vous voyez les nouveautés après chaque mise à jour. Elle se met à jour toute seule : l'île dit quand une nouvelle version sort, et un clic l'installe.

## Télécharger

[**Installer Sumi depuis le Microsoft Store**](https://apps.microsoft.com/detail/9P4NNPQ8RQT4), où elle s'appelle Sumi Island (Windows 10 et 11, 64 bits). Microsoft la signe : Windows n'affiche aucun avertissement, et le Store la met à jour.

Ou [téléchargez Sumi-setup.exe](https://github.com/Rateur/sumi/releases/latest/download/Sumi-setup.exe), ou choisissez une version sur la [page des releases](https://github.com/Rateur/sumi/releases).

`Sumi-setup.exe` n'est pas encore signé. Votre navigateur peut le retenir comme peu téléchargé : conservez-le depuis sa liste de téléchargements. Windows signale ensuite un éditeur inconnu : cliquez sur **Informations complémentaires**, puis **Exécuter quand même**. Voir la [politique de signature du code](https://sumi-island.com/fr/docs/code-signing/).

Sumi se lance avec Windows. Faites un clic droit sur l'île ou sur son icône dans la zone de notification pour ouvrir ses [réglages](https://sumi-island.com/fr/docs/settings/) ou le quitter.

## Feuille de route

Chaque étape sort dans sa propre version. La 1.1 est en cours. Les étapes plus lointaines n'ont pas encore de numéro. La 1.0 est sortie avant que toutes les cases soient cochées : ce qui reste vient après.

- [x] L'île en haut de l'écran, avec l'heure (0.1.0)
- [x] Les animations à ressort : posez le curseur sur l'île et elle s'élargit, cliquez et elle s'ouvre (0.2.0)
- [x] Elle se masque quand un jeu ou une vidéo est en plein écran (0.3.0)
- [x] La musique de toute app que Windows sait piloter (Spotify, navigateurs, VLC…) : pochette, précédent, lecture/pause, suivant, progression ; l'heure passe dans une bulle à côté (0.4.0)
- [x] Un point orange ou vert quand une app utilise le micro ou la caméra, avec l'app et un bouton muet sous le curseur (0.5.0)
- [x] Une barre de commande (`Win+Alt+S`) : un minuteur, une app, une question pour Claude, ChatGPT, Gemini, Perplexity ou un moteur de recherche ; des minuteurs sur l'île, dès `25m` (0.6.0)
- [x] Ranger l'île en un fin trait en haut d'un balayage, ou seule au repos ; une icône vivante dans la zone de notification, avec le micro, la caméra et la musique, qui la range ou la fait revenir (0.7.0)
- [x] La météo depuis la barre de commande, via [Open-Meteo](https://open-meteo.com) ; les batteries du PC et de ses appareils Bluetooth, y compris celles que Windows n'affiche pas, avec un coup d'œil quand vous branchez le PC, quand sa batterie faiblit ou qu'un appareil se connecte (0.8.0)
- [x] L'historique du presse-papiers dans la barre de commande (`Win+Alt+V`), chaque élément collé là où vous étiez, avec son action sur Tab ; une capture (`Win+Alt+C`) qui copie une couleur, un texte ou un code QR depuis l'écran (0.9.0)
- [x] Les réglages (langue, raccourcis, lancement avec Windows, ce qui se range seul, le carillon du minuteur, l'alerte de batterie) (0.10.0)
- [x] L'utilisation de votre PC, en direct, et ses températures, depuis la barre de commande (`cpu`, `temp`), avec une alerte quand une pièce chauffe trop ; la batterie des souris Razer sur leur dongle USB (0.11.0)
- [x] Choisir l'écran où se trouve l'île, et la garder hors des partages d'écran (0.12.0)
- [x] Des réglages à l'encre de Sumi : une pilule de pages, et l'île montre ce que change chaque page ; les nouveautés après chaque mise à jour (0.13.0)
- [x] Calculs et conversions dans la barre : `12*7`, `5 km en mi` ; `grand` montre une réponse en très gros (0.13.0)
- [x] La barre apprend de vos choix, sans IA : ce que vous choisissez passe en premier, et la barre vide propose ce que vous utilisez à cette heure-ci ; `Win+Alt+A`, ou `?` dans la barre, liste toutes les actions qu'elle comprend ; Sumi se met à jour depuis l'île (0.14.0)
- [x] Sites, dossiers et fichiers depuis la barre : `github.com`, `~\Téléchargements` ; les pages des Paramètres de Windows par leur nom : `bluetooth`, `paramètres du son` ; Ctrl+Entrée montre où se trouve une app ou un fichier ; fichiers et dossiers par leur nom, depuis un index que Sumi garde en mémoire : `f rapport` (0.15.0)
- [x] Le [Microsoft Store](https://apps.microsoft.com/detail/9P4NNPQ8RQT4), sans avertissement de Windows (1.0.0)
- [ ] Windows depuis la barre : `volume 30`, `muet`, `luminosité 60`, Bluetooth, Wi-Fi, mode sombre ; le volume s'affiche sur l'île (1.1)
- [ ] Masquer l'île quand une app de votre choix est au premier plan : un contributeur s'en occupe, et elle arrivera dans la version en cours quand elle sera prête ([#133](https://github.com/Rateur/sumi/issues/133))
- [ ] Verrouiller, mettre en veille, redémarrer ou éteindre depuis la barre, et les outils de Windows par leur nom : `emoji`, `dictée`, `capture d'écran`
- [ ] Les images dans l'historique du presse-papiers : les coller n'importe où, copier leur texte ou les enregistrer ([#146](https://github.com/Rateur/sumi/issues/146))
- [ ] Une app déjà ouverte revient au lieu de s'ouvrir deux fois, et la barre s'ouvre sur le texte sélectionné
- [ ] Vos propres mots-clés : `yt lofi` cherche sur YouTube, `proj` ouvre un dossier ; choisissez l'assistant par défaut
- [ ] Rappels à heure dite : `demain 9h dentiste`
- [ ] Dans une boîte Ouvrir ou Enregistrer, nommez un dossier dans la barre pour y aller
- [ ] Une étagère : déposez des fichiers sur l'île, ressortez-les ou partagez-les plus tard
- [ ] Plus de batteries : les claviers et souris sur un récepteur Logitech, et les enceintes JBL au protocole plus récent, comme la Go 5 et la Xtreme 5

## Comment c'est fait

<p>
  <img alt="Rust" src="https://img.shields.io/badge/Rust-000000?style=flat-square&logo=rust&logoColor=white">
  <img alt="Tauri 2" src="https://img.shields.io/badge/Tauri_2-24C8DB?style=flat-square&logo=tauri&logoColor=white">
  <img alt="Svelte 5" src="https://img.shields.io/badge/Svelte_5-FF3E00?style=flat-square&logo=svelte&logoColor=white">
  <img alt="TypeScript" src="https://img.shields.io/badge/TypeScript-3178C6?style=flat-square&logo=typescript&logoColor=white">
  <img alt="Vite" src="https://img.shields.io/badge/Vite-646CFF?style=flat-square&logo=vite&logoColor=white">
</p>

Sumi est une app [Tauri 2](https://v2.tauri.app). Un cœur en Rust dialogue avec Windows : il place la fenêtre, laisse passer les clics, lit l'état des médias, du micro, de la caméra, des batteries et du presse-papiers, et fige l'écran pour une capture. Une interface en [Svelte 5](https://svelte.dev) et TypeScript dessine l'île dans WebView2, le moteur de navigateur déjà intégré à Windows : Sumi n'embarque donc pas son propre navigateur, et l'installateur reste léger.

## Confidentialité

Sumi ne collecte rien : ni compte, ni télémétrie. Le réseau ne sert qu'à deux choses. Les mises à jour, activées d'office : au démarrage, ou quand vous ouvrez les réglages, Sumi demande sa dernière version à GitHub, qui voit votre adresse IP. Désactivez **Vérifier chaque jour** dans les réglages pour l'arrêter. Et la météo, seulement après votre accord dans la barre de commande : à chaque demande, [Open-Meteo](https://open-meteo.com) reçoit la ville tapée et votre adresse IP, qu'il garde dans ses journaux jusqu'à 90 jours ([conditions](https://open-meteo.com/en/terms)). Votre oui et la dernière ville demandée restent sur ce PC, chiffrés pour votre compte Windows, jusqu'à ce que vous choisissiez **Oublier la météo** dans le menu de l'icône de Sumi ou dans ses réglages. L'historique du presse-papiers, une fois autorisé, reste sur ce PC, chiffré pour votre compte Windows, et n'est envoyé nulle part. De même pour ce que la barre de commande apprend de vos habitudes, tant que vous ne le désactivez pas. L'écran figé d'une capture reste en mémoire et disparaît dès qu'elle se termine, et son texte est lu sur ce PC par Windows. Vos réglages sont un simple fichier sur ce PC, qui ne contient que vos choix.

## Contribuer

Le code arrive d'abord sur la branche `dev`. Lisez [le guide de contribution](https://sumi-island.com/fr/docs/contribute/) avant d'ouvrir une pull request : il liste ce que vérifie une relecture, du nommage à la doc dans les deux langues. [Fonctionnement de l'île](https://sumi-island.com/fr/docs/design/) décrit le comportement de l'île, et les agents de code commencent par [AGENTS.md](../../AGENTS.md) (en anglais). Questions et retours sont les bienvenus dans les [Discussions](https://github.com/Rateur/sumi/discussions).

## Licence

[MIT](../../LICENSE). Données météo d'[Open-Meteo](https://open-meteo.com), sous licence [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/deed.fr).
