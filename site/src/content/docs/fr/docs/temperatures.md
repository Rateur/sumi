---
title: Températures
description: Les températures de votre carte graphique et de vos SSD depuis la barre de commande, et un coup d'œil quand une pièce chauffe trop.
---

Tapez `température` dans la barre de commande pour les températures de votre carte graphique et de vos SSD. Un coup d'œil s'affiche quand une pièce chauffe trop.

## Ce que Sumi lit

- **La carte graphique**, par DirectX, comme le Gestionnaire des tâches. La deuxième carte graphique d'un portable dort quand rien ne s'en sert : Sumi ne la lit que quand elle est éveillée, pour ne jamais la réveiller. Endormie, elle n'est pas listée. Une carte graphique sans capteur, comme souvent celles d'Intel, non plus.
- **Les SSD NVMe**, par leur propre capteur. Les autres disques ne sont pas lus : un disque dur se remettrait à tourner pour ça.
- **Pas le processeur.** Le lire demande un pilote noyau, et Sumi n'en installe jamais.

Rien de tout ça ne demande de droits d'administrateur.

## Le panneau des températures

- **Ouvrez-le** depuis la barre de commande : tapez `température` et appuyez sur Entrée. Un clic sur le coup d'œil de surchauffe l'ouvre aussi.
- **Une ligne par pièce** : les cartes graphiques, puis les SSD, chacun avec son anneau, son nom et sa température. Six lignes au plus.
- **L'anneau se remplit** à mesure que la pièce approche de la température où elle alerte. **Vert**, tout va bien. **Rouge**, elle y est ou au-dessus.
- Il se ferme comme tous les panneaux : Échap, ou un clic ailleurs.

## L'alerte de surchauffe

- **Quand** : une pièce à sa limite ou au-dessus sur deux lectures de suite, à une minute d'écart. Ensuite, elle attend que la pièce soit redescendue 5 °C sous sa limite pour pouvoir alerter de nouveau.
- **Le coup d'œil** : l'anneau de la pièce, en rouge, puis sa température et, dessous, son nom, pendant 3 secondes. Pendant un jeu, un appel ou quand Windows vous dit occupé, il attend, et s'affiche dès que l'île revient. Il fait revenir l'île rangée.
- **La limite** : **Recommandé**, par défaut, est celle que donne chaque pièce : la température d'alerte d'un SSD, comme 81 °C, ou celle de la carte graphique. Une pièce qui n'en donne pas alerte à 85 °C pour une carte graphique et à 70 °C pour un SSD. Vous pouvez choisir 70, 80 ou 90 °C à la place, dans les [réglages](../settings/).
- **Désactivez-la** dans les réglages. Tant qu'elle est activée, Sumi lit les températures une fois par minute. C'est la seule chose que Sumi fait au repos : rien ne le prévient quand une pièce chauffe. Désactivée, il ne les lit qu'à l'ouverture de la barre de commande ou du panneau, et rien ne tourne.

## Dans la barre de commande

Tapez `température`, `températures`, `temp`, `temps` ou `chaleur`, ou juste `tem` ou `chal`, ou en anglais `temperature` ou `heat`. La pastille est la réponse : `Carte graphique 57 °C · SSD 54 °C`. Entrée ouvre le panneau. Quand rien n'est lisible, la pastille dit « Aucune température lisible sur ce PC » et Entrée ne fait rien.

## Limites

- Pas de température du processeur : voir plus haut.
- Une carte graphique endormie n'est pas listée et n'alerte pas : elle est froide.
- Les disques SATA, les disques durs et les clés USB ne sont pas lus.
- La limite d'une pièce est celle que son fabricant donne à Windows. Une carte graphique n'en donne souvent pas : 85 °C la remplace.

## Confidentialité

Les températures viennent de Windows et des SSD eux-mêmes, et restent sur votre PC. Rien n'est écrit dans un journal, stocké ni envoyé. Vos réglages ne gardent que l'état de l'alerte et la limite choisie.
