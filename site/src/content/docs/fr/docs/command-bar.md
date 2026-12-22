---
title: Barre de commande
description: "Appuyez sur Win+Alt+S et tapez une app, un site, un calcul, un minuteur ou une question pour Claude ou ChatGPT. Gratuite, pour Windows 10 et 11."
head:
  - tag: title
    content: "Barre de commande pour Windows : apps, fichiers, calculs | Sumi"
---

Appuyez sur `Win+Alt+S` et l'île devient une barre. Tapez, regardez la pastille à droite, puis appuyez sur Entrée. Appuyez à nouveau sur le raccourci ou sur Échap pour la refermer. Si une autre app l'utilise déjà, le raccourci est `Alt+Maj+S`. Vous pouvez en choisir un autre dans les [réglages](../settings/).

## Que taper

- **Un minuteur** : `25m`, `90s`, `1h30`, `minuteur 10m` ou `mets un minuteur d'une demi-heure`. La barre se replie en minuteur : voir [Minuteurs](../timers/).
- **Un calcul** : `12*7`, `12 × 7`, `2^10`, `(1+2)*3`, `√16`, `80 + 20 %` ou `15 % de 80`. La pastille donne la réponse, et Entrée la copie. La virgule sert de séparateur décimal, le point aussi.
- **Une conversion** : un nombre, une unité, puis `en`, `in` ou `to` et une autre unité : `5 km en mi`, `100 °F en °C`, `2 h en min`, `1 Go en Mio`. Longueurs, masses, volumes, vitesses, durées, données, températures et surfaces. La pastille donne la réponse, et Entrée la copie avec son unité.
- **En très gros** : `grand`, puis n'importe quoi : `grand 12*7` affiche 84 en très gros sur l'île, `grand quelle heure est-il` l'heure. Tout autre texte s'affiche tel quel, assez gros pour qu'on le lise de loin : `grand bonjour` affiche « bonjour ». Un clic dessus, Échap ou un clic ailleurs le ferme.
- **Une app** : son nom tel que le menu Démarrer l'affiche, comme `Discord`, ses quatre premières lettres ou plus, comme `disc`, ou un verbe et son nom, comme `lance spotify`, ou `ouvre les paramètres` pour les Paramètres de Windows. Un accent oublié ne gêne pas, et après un verbe, une faute de frappe non plus.
- **Un site** : `github.com`, `lemonde.fr/international`, ou une adresse entière qui commence par `https://` ou `http://`. Entrée l'ouvre dans votre navigateur. Une app qui porte ce nom passe d'abord, comme Battle.net, et Tab donne le site.
- **Un fichier ou un dossier** : son chemin, depuis un lecteur (`C:\Users`), depuis votre dossier (`~\Downloads`) ou depuis une variable (`%APPDATA%`), guillemets compris. La pastille le nomme, par exemple `Ouvrir Téléchargements`, et Entrée l'ouvre : un dossier dans l'Explorateur, un document, une image, de la musique, une vidéo ou une archive dans son app. Tout autre fichier, comme un programme, un script ou un raccourci, ne se lance jamais : la pastille dit `Afficher`, et Entrée le montre sélectionné dans son dossier. Tant que Sumi n'a pas trouvé le chemin, la pastille affiche `…` et Entrée ne fait rien ; un chemin absent de ce PC le dit. Demander d'ouvrir, d'afficher ou de rejoindre un chemin, comme `ouvre C:\Users`, n'envoie rien nulle part : la pastille vous demande de taper le chemin seul. Une question sur un chemin, comme `comment vider %TEMP%`, part vers l'assistant comme les autres.
- **Un fichier ou un dossier par son nom** : `f`, puis des mots de son nom, trouve un fichier : `f rapport`, `f budget 2026`. `dossier Projets` trouve un dossier, `fichier rapport` un fichier. Deux fichiers du même nom montrent chacun leur dossier : `rapport.pdf · Documents`. Activez d'abord **Chercher dans mes fichiers** dans les réglages, page Barre de commande : jusque-là, `f rapport` le dit, et Entrée ouvre cette page. La pastille montre le meilleur résultat, « Ouvrir rapport.pdf », et Tab les quatre suivants. Les noms se trouvent sans majuscules ni accents, tous les mots dans n'importe quel ordre. La recherche porte sur votre Bureau, vos Documents, Téléchargements, Images, Musique et Vidéos, et ouvre un fichier comme un chemin tapé.
- **L'heure ou la date** : `quelle heure est-il` ou `on est quel jour`. La pastille donne la réponse, et Entrée l'affiche dans l'île avec la date.
- **La batterie** : `batterie`, `autonomie` ou `niveau de batterie`, ou juste leur début, `bat`. La pastille donne le niveau, d'où vient le courant et vos appareils connectés, et Entrée ouvre le panneau des batteries. Voir [Batterie](../battery/).
- **L'utilisation** : `processeur`, `carte graphique`, `mémoire` ou `ram`, `disque`, `réseau`, ou `utilisation`, `perf` ou `système` pour le processeur et la mémoire. La pastille donne le chiffre, comme `Processeur 12 % · Mémoire 9,8 / 32 Go`, et Entrée ouvre le panneau de l'utilisation et des températures, en direct. Voir [Utilisation et températures](../temperatures/).
- **Les températures** : `température`, `temp`, `temps` ou `chaleur`, ou juste leur début, `tem` ou `chal`. La pastille donne chaque pièce, comme `Carte graphique 57 °C · SSD 54 °C`, et Entrée ouvre le même panneau. Voir [Utilisation et températures](../temperatures/).
- **La météo** : `météo à Lyon`, `météo Lyon demain`, ou `météo` seul pour la dernière ville demandée. La première fois, la barre demande avant que rien ne soit envoyé. Voir [Météo](../weather/).
- **L'historique du presse-papiers** : `presse-papiers`, `presse` ou `historique`. Entrée ouvre la liste dans la barre, comme `Win+Alt+V`. Voir [Historique du presse-papiers](../clipboard/).
- **La capture** : `capture`, `capturer` ou `pipette`. Entrée replie la barre en capture, comme `Win+Alt+C`. Voir [Capture](../capture/).
- **Les réglages de Sumi** : `réglages`, `paramètres` ou `réglages de Sumi`. Tab passe à l'app Paramètres de Windows. Voir [Réglages](../settings/).
- **Une page des Paramètres de Windows** : son nom, seul ou avec `paramètres` : `bluetooth`, `wifi`, `paramètres du son`, `ouvre les paramètres d'affichage`, `éclairage nocturne`, `fond d'écran`, `applications par défaut`, `windows update`, et une quarantaine d'autres, en français ou en anglais. La pastille affiche `Paramètres · Bluetooth`, et Entrée ouvre cette page. Une app qui porte ce nom passe d'abord, comme Caméra, de même qu'une app que le mot désigne après `ouvre` seul : `ouvre le clavier` ouvre Clavier visuel, `paramètres du clavier` la page. Tab donne l'autre. Un mot qui veut dire autre chose seul a besoin de `paramètres` : `réseau` donne l'utilisation, `paramètres réseau` la page.
- **Une question** : tout le reste va à Claude. Nommez d'abord un assistant pour en choisir un autre : `demande à chatgpt …`, `gemini …`, `perplexity …`, ou `cherche …` pour le moteur de recherche.

Un mot seul de trois lettres ou plus qui commence un mot de la barre donne sa réponse : `bat` les batteries, `tem` les températures, `proc` l'utilisation, `heu` l'heure, `dat` la date, `mét` la météo, `pres` l'historique du presse-papiers, `cap` la capture. Une app dont le nom commence aussi ainsi vient ensuite avec Tab.

Écrivez comme vous parlez : autour d'un verbe, `stp`, `tu peux` ou `hey Sumi` ne changent rien, la ponctuation non plus. `tu peux ouvrir Spotify stp ?` ouvre Spotify. Un mot seul n'ouvre une app que si une seule app commence ainsi. Si deux le font, comme `disco` pour Discord et Disco Elysium, la pastille demande à Claude et Tab propose les deux. Un verbe à la forme négative, comme `n'ouvre pas Spotify`, est une question.

## La pastille

La pastille dit ce que fera Entrée, avant que vous appuyiez. Elle apprend de vos habitudes : voir [Vos habitudes](#vos-habitudes).

- **Entrée**, ou un clic sur la pastille, fait ce qu'elle dit.
- **Tab** passe à la cible suivante, **Maj+Tab** à la précédente : la première proposition, les apps à égalité, Claude, ChatGPT, Gemini, Perplexity, puis le moteur de recherche. Ainsi, `notes` ouvre Notes, et un Tab pose plutôt la question à Claude.
- **Échap** referme la barre et rend le focus à la fenêtre où vous étiez. Un clic ailleurs ou un changement d'app la referme aussi.
- **Ctrl+Entrée** montre le fichier d'une app ou d'un chemin dans son dossier, dans l'Explorateur : tant que Ctrl est enfoncé, la pastille le dit, `Dossier · Discord`. Une app du Microsoft Store n'a pas de dossier à montrer : sa pastille ne change pas. Sur tout le reste, Ctrl+Entrée fait comme Entrée.
- **Ctrl+,** referme la barre et ouvre les réglages de Sumi.

## Tout ce qu'elle fait

Appuyez sur **Win+Alt+A** de n'importe où, ou tapez `?` seul dans la barre : elle liste ce qu'elle fait, chaque action avec une ligne qui la lance, comme `25m` pour un minuteur ou `cpu` pour l'utilisation. Tapez pour filtrer, **↑** et **↓** pour choisir. **Entrée** ouvre ce qui n'a besoin de rien d'autre, comme les batteries ou la capture. Pour le reste, comme un minuteur ou une question, elle met la ligne dans la barre, à modifier ou à envoyer. **Échap** ou à nouveau **Win+Alt+A** la ferme.

## Vos habitudes

La barre s'adapte à vous au fil de l'usage :

- **Ce que vous choisissez passe en premier.** Choisissez deux fois la même cible pour une ligne, avec Tab puis Entrée, et Entrée y va directement la fois suivante. `disco` ouvre alors Disco Elysium si c'est ce que vous choisissez, et non Discord.
- **La barre vide propose ce que vous voudrez sans doute.** Ouvrez la barre sans rien taper : la pastille propose ce que vous utilisez à cette heure-ci, Spotify le soir, la météo le matin. Tab passe aux deux suivantes, et taper les remplace.

Sumi apprend en comptant, sans IA : chaque ligne tapée, ce qu'Entrée en a fait, et les heures où vous l'utilisez. Les usages récents comptent davantage, donc une nouvelle habitude prend le dessus en quelques jours, et ce que vous n'utilisez plus s'efface. La barre ne fait que réordonner ce qu'elle proposerait de toute façon, et ne garde jamais une question envoyée à un assistant, un calcul ni un texte en très gros. Ce qu'elle apprend reste sur ce PC, chiffré par Windows pour votre compte. Désactivez **Apprendre de vos habitudes** dans les Réglages, à la page Barre de commande, et tout est effacé : la même ligne donne alors toujours la même pastille.

## Où va votre question

Sumi ne répond pas. Il ouvre l'assistant avec votre question déjà écrite, et c'est là que vous l'envoyez. Claude s'ouvre dans son app si elle est installée. ChatGPT, Gemini, Perplexity et le moteur de recherche s'ouvrent dans votre navigateur, et la pastille l'indique.

Après Entrée, l'île montre un instant ce qui s'ouvre. Si rien ne peut s'ouvrir, elle le dit.

## Confidentialité

Sumi n'envoie rien de ce que vous tapez, sauf une ville à Open-Meteo une fois que vous avez autorisé la météo : voir [Météo](../weather/). La liste des apps est lue dans le menu Démarrer et reste en mémoire. Un chemin est cherché sur ce PC pendant la frappe, jamais sur un lecteur réseau. Avec **Chercher dans mes fichiers**, Sumi garde en mémoire les noms de ce que contiennent vos dossiers, jamais dans un fichier, et les oublie quand vous le désactivez : voir [Confidentialité](../privacy/). Ce que vous tapez n'est jamais enregistré, sauf la dernière ville de la météo et, tant que **Apprendre de vos habitudes** est activé, les lignes dont la barre apprend la réponse (voir [Vos habitudes](#vos-habitudes)), et la ligne est effacée quand la barre se ferme. Votre question ne quitte votre PC que par l'app ou le site que vous avez choisi, après Entrée.

## Limites

- Une seule chose par ligne : un minuteur, un calcul, une conversion, du très gros texte, une app, un site, un fichier ou un dossier, une page des Paramètres, l'heure, la batterie, l'utilisation, les températures, la météo, l'historique du presse-papiers, la capture, les réglages de Sumi ou une question.
- Le début d'un mot qui peut encore devenir une question ou un mot de la barre, comme `expl` (« explique ») ou `what`, n'ouvre pas d'app seul. Tapez le nom entier : `explorateur`, `whatsapp`.
- Un chemin réseau, comme `\\serveur\partage` ou un lecteur réseau, n'est pas cherché : la pastille le dit, et Entrée ne fait rien. Un site a besoin d'une fin connue, comme `.com` ou `.fr`, ou de `https://` devant : `notes.md` reste une question.
- Une app installée il y a quelques minutes peut n'apparaître qu'à la prochaine ouverture de la barre.
- Tant que l'île est masquée en plein écran, le raccourci ne fait rien.
