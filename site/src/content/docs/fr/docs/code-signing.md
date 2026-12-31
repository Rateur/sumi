---
title: Politique de signature du code
description: Comment l'installateur Windows de Sumi est construit, vérifié et signé.
---

Chaque version Windows de Sumi est construite à partir du code public de [ce dépôt](https://github.com/Rateur/sumi) par son workflow de publication, sur les machines de GitHub. Rien n'est construit à la main, et chaque installateur porte une attestation de build de GitHub qui le relie au commit dont il vient.

## Signature

L'installateur publié sur GitHub n'est pas encore signé : Windows signale donc un éditeur inconnu. Le [Microsoft Store](https://apps.microsoft.com/detail/9P4NNPQ8RQT4) signe les apps qu'il distribue : installer Sumi depuis le Store ne provoque aucun avertissement.

Vous pouvez aussi vérifier qu'un installateur a bien été construit par le workflow de publication de ce dépôt, à partir de son code public :

```bash
gh attestation verify Sumi-setup.exe -R Rateur/sumi
```

## Mises à jour

Chaque mise à jour que Sumi installe toute seule est signée avec la clé de Sumi. La clé publique est dans le code de Sumi (`src-tauri/tauri.conf.json`), et la clé privée est un secret de ce dépôt que seul le workflow de publication lit. Sumi vérifie chaque téléchargement avec la clé publique avant de lancer l'installateur, et refuse celui qui ne correspond pas. Voir [Mises à jour](../updates/).

## Rôles

- **Auteurs et relecteurs :** [Rateur](https://github.com/Rateur). Les changements des autres arrivent par pull request, que Rateur relit avant de les fusionner.
- **Approbateurs :** [Rateur](https://github.com/Rateur), qui approuve chaque version.

Chaque membre utilise la double authentification sur GitHub.

## Confidentialité

Sumi fait deux sortes de requêtes : la recherche de mises à jour, que vous pouvez désactiver, et la météo, une fois que vous l'avez autorisée. Voir la [page Confidentialité](../privacy/).
