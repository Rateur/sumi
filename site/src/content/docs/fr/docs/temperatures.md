---
title: Utilisation et températures
description: "Tapez temp pour la température de votre carte graphique et de vos SSD, ou cpu pour l'utilisation en direct. Pas de température du processeur."
head:
  - tag: title
    content: "Température de la carte graphique et du SSD sur PC | Sumi"
---

Tapez `processeur` ou `température` dans la barre de commande : la pastille donne la réponse, et Entrée ouvre un panneau avec l'utilisation de votre PC, en direct, à côté de ses températures. Un coup d'œil s'affiche quand une pièce chauffe trop.

## Ce que Sumi lit

### L'utilisation

- **Le processeur** : la part du temps où il travaille.
- **La mémoire** : ce qui est utilisé, sur tout ce qu'il y a.
- **La carte graphique** : son moteur le plus occupé, toutes les apps ensemble, comme le Gestionnaire des tâches l'affiche.
- **Le disque** : le temps d'activité du disque le plus occupé.
- **Le réseau** : le débit en ce moment de la connexion la plus occupée.

Windows compte tout ça lui-même, et Sumi ne fait que lire ses comptes : on ne demande rien à la carte graphique endormie d'un portable, elle n'est donc pas réveillée.

### Les températures

- **La carte graphique**, par DirectX, comme le Gestionnaire des tâches. La deuxième carte graphique d'un portable dort quand rien ne s'en sert : Sumi ne la lit que quand elle est éveillée, pour ne jamais la réveiller. Endormie, elle n'est pas listée. Une carte graphique sans capteur, comme souvent celles d'Intel, non plus.
- **Les SSD NVMe**, par leur propre capteur. Les autres disques ne sont pas lus : un disque dur se remettrait à tourner pour ça.
- **Pas le processeur.** Le lire demande un pilote noyau, et Sumi n'en installe jamais.

Rien de tout ça ne demande de droits d'administrateur.

## Le panneau

- **Ouvrez-le** depuis la barre de commande : tapez par exemple `processeur`, `mémoire`, `utilisation` ou `température`, et appuyez sur Entrée. Un clic sur le coup d'œil de surchauffe l'ouvre aussi.
- **Deux colonnes** : l'utilisation à gauche, les températures à droite, chaque ligne avec son anneau, son nom et sa valeur. Six lignes au plus par colonne. Sur un PC sans température lisible, l'utilisation est seule.
- **L'utilisation est en direct** : elle change sur place chaque seconde tant que le panneau est ouvert, et Sumi arrête de la lire dès qu'il se ferme. Ses anneaux sont blancs : un PC occupé n'est pas une alerte. L'anneau de la mémoire se remplit selon la part utilisée, celui du réseau selon la part du débit de la connexion.
- **L'anneau d'une température se remplit** à mesure que la pièce approche de la température où elle alerte. **Vert**, tout va bien. **Rouge**, elle y est ou au-dessus.
- Il se ferme comme tous les panneaux : Échap, ou un clic ailleurs.

## L'alerte de surchauffe

- **Quand** : une pièce à sa limite ou au-dessus sur deux lectures de suite, à une minute d'écart. Ensuite, elle attend que la pièce soit redescendue 5 °C sous sa limite pour pouvoir alerter de nouveau.
- **Le coup d'œil** : l'anneau de la pièce, en rouge, puis sa température et, dessous, son nom, pendant 3 secondes. Pendant un jeu, un appel ou quand Windows indique que vous êtes occupé, il attend, et s'affiche dès que l'île revient. Il fait revenir l'île rangée.
- **La limite** : **Recommandé**, par défaut, est celle que donne chaque pièce : la température d'alerte d'un SSD, comme 81 °C, ou celle de la carte graphique. Une pièce qui n'en donne pas alerte à 85 °C pour une carte graphique et à 70 °C pour un SSD. Vous pouvez choisir 70, 80 ou 90 °C à la place, dans les [réglages](../settings/).
- **Désactivez-la** dans les réglages. Tant qu'elle est activée, Sumi lit les températures une fois par minute. C'est la seule chose que Sumi fait au repos : rien ne le prévient quand une pièce chauffe. Désactivée, il ne les lit qu'à l'ouverture de la barre de commande ou du panneau, et rien ne tourne.

## Dans la barre de commande

- **L'utilisation** : `processeur` ou `cpu`, `carte graphique` ou `gpu`, `mémoire` ou `ram`, `disque`, `réseau`, chacun pour sa pièce, comme `Carte graphique 37 %`. `perf`, `performances`, `utilisation` ou `système` donnent le processeur et la mémoire : `Processeur 12 % · Mémoire 9,8 / 32 Go`. Dès quatre lettres, leur début marche aussi : `proc`, `util`, ou `mém` avec son accent. En anglais : `processor`, `memory`, `disk`, `network`, `performance`, `usage` ou `system`. La pastille lit l'utilisation une fois, quand vous tapez l'un de ces mots. Entrée ouvre le panneau, où elle est en direct.
- **Les températures** : `température`, `températures`, `temp`, `temps` ou `chaleur`, ou juste `tem` ou `chal`, ou en anglais `temperature` ou `heat`. La pastille est la réponse : `Carte graphique 57 °C · SSD 54 °C`. Entrée ouvre le panneau. Quand rien n'est lisible, la pastille dit « Aucune température lisible sur ce PC » et Entrée ne fait rien.

## Limites

- Le chiffre du processeur peut différer de quelques points de celui du Gestionnaire des tâches : sur Windows 11, celui-ci compte aussi l'accélération du processeur.
- Un seul chiffre pour les cartes graphiques : le moteur le plus occupé de toutes.
- Le disque et le réseau montrent le disque et la connexion les plus occupés, pas leur total.
- Pas de température du processeur : voir plus haut.
- Une carte graphique endormie n'est pas listée et n'alerte pas : elle est froide.
- Les disques SATA, les disques durs et les clés USB ne sont pas lus.
- La limite d'une pièce est celle que son fabricant donne à Windows. Une carte graphique n'en donne souvent pas : 85 °C la remplace.

## Confidentialité

L'utilisation et les températures viennent de Windows et des SSD eux-mêmes, et restent sur votre PC. L'utilisation n'est lue que quand vous tapez l'un de ses mots dans la barre de commande, et tant que le panneau est ouvert. Rien n'est écrit dans un journal, stocké ni envoyé. Vos réglages ne gardent que l'état de l'alerte et la limite choisie.
