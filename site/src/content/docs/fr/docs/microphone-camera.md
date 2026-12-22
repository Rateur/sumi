---
title: Micro et caméra
description: "Un point orange s'affiche en haut de l'écran quand une app utilise votre micro, un vert pour la caméra. Passez dessus pour voir laquelle et couper le micro."
head:
  - tag: title
    content: "Quelle application utilise votre micro sur Windows | Sumi"
---

Quand une app utilise votre micro ou votre caméra, un petit disque noir se détache à côté de l'île, comme sur iPhone. Son point est orange pour le micro seul, et vert dès qu'une caméra est allumée, avec ou sans le micro. L'île et sa musique ne bougent jamais pour lui.

## Quelle app

- **Posez le curseur sur le disque** et il s'ouvre en carte. Chaque app s'affiche avec son icône, ce qu'elle utilise et depuis quand.
- **Éloignez le curseur** et la carte se referme. Échap et un clic ailleurs la referment aussi.
- **Cliquez sur une app** pour faire passer sa fenêtre au premier plan, même réduite ou cachée près de l'horloge.

## Micro coupé et caméra

- **Le bouton micro** coupe, avec la coupure du micro de Windows, les micros par défaut et chaque micro qu'une app utilise. Réactiver le micro ne rallume que ceux que Sumi a coupés, ou tous s'ils ont été coupés dans Windows. Tant qu'il est coupé, un micro barré reste dans le disque, pour ne jamais l'oublier.
- **Le bouton caméra** fait passer au premier plan l'app qui filme, là où se trouve son propre bouton caméra. Windows ne permet pas de couper la caméra de toutes les apps sans droits administrateur.
- **Le bouton réglages** ouvre la page de confidentialité de Windows pour la caméra ou le micro.

Les boutons suivent ce qui est utilisé : pas de bouton Muet quand seule la caméra tourne, sauf si le micro est coupé.

## Limites

- Une app qui capte le son ou l'image sans passer par les couches audio et caméra de Windows n'est pas vue.
- Un micro qu'une app se met à utiliser après la coupure n'est pas coupé : le micro barré disparaît, et un clic sur Muet le coupe aussi.
- La coupure propre à une app, dans Discord ou Teams par exemple, ne s'affiche pas : le micro barré, c'est seulement la coupure du micro de Windows.
- Au toucher ou au stylet, le premier appui sur le disque atteint l'app en dessous ; le second ouvre la carte.
- Quand une app lancée en administrateur, comme le Gestionnaire des tâches, a le focus, Windows cache Échap et les clics à Sumi : éloignez le curseur pour refermer la carte.
- Après un redémarrage du service audio de Windows, le disque et le bouton micro peuvent ne plus marcher jusqu'à ce que vous redémarriez Sumi.
- Les apps qui utilisent le micro ou la caméra restent sur votre PC.
