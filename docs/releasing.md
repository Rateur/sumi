# Releasing

For maintainers. A release goes from `dev` to `main`, then a tag on `main` builds the installer.

1. **Prepare, on a branch from `dev`.** Bump the version:

   ```bash
   npm version 0.2.0 --no-git-tag-version
   ```

   Set the same version in `src-tauri/Cargo.toml`, then run `cargo update -p sumi --offline` in `src-tauri`. Run `npm run notices`, which brings the crates' licences in `THIRD_PARTY_NOTICES.md` up to date. Add a section to `CHANGELOG.md`, written for users, not developers. Then bring everything users read up to date, in English and French:

   - the README: the note on what the current version does, and the roadmap's box for this version;
   - the site: the roadmap in `site/src/i18n/home.ts`, in both languages (the line's tag, and its live preview if the feature has one), the home page if it shows the feature, and the feature's page in the docs;
   - a short GIF of the new feature in `.github/assets/`, recorded from the site's showcase island (`npm run dev` in `site/` builds it first);
   - the README's demo GIF, `.github/assets/demo.gif`, recorded again so it shows the new feature too.

   Open a pull request into `dev` titled `chore: release 0.2.0`.

2. **Ship to `main`.** Open a pull request from `dev` to `main` and merge it with **Create a merge commit**. Merging puts the site online through the Site workflow.

3. **Tag `main`.**

   ```bash
   git fetch origin
   git tag v0.2.0 origin/main
   git push origin v0.2.0
   ```

4. **Publish.** The tag starts the Release workflow. It checks that the tag matches the version, builds the installer, signs the update with the `TAURI_SIGNING_PRIVATE_KEY` secret and its password, and opens a draft release with the notes from `CHANGELOG.md`, the installer, its `.sig` and `latest.json`, which every Sumi from 0.14 asks for. Until the release is published, `latest.json` stays out of `releases/latest`, so no Sumi updates to a draft. Put the GIF at the top of the notes (`https://raw.githubusercontent.com/Rateur/sumi/v0.2.0/.github/assets/<name>.gif`) and the [code signing policy](https://sumi-island.com/docs/code-signing/) link at the bottom. Install the attached `Sumi-setup.exe`, then click **Publish release** with **Set as the latest release** checked. Then check the site: its download links point to this release now.

   Each installer carries a build attestation. Anyone can check it came from this repository's workflow:

   ```bash
   gh attestation verify Sumi-setup.exe -R Rateur/sumi
   ```

Leave **Set as a pre-release** unchecked, except for test builds like `0.2.0-beta.1`: GitHub skips pre-releases when it resolves `releases/latest`, and the download links point there.

5. **The Microsoft Store follows.** The release also carries `Sumi_<version>.0_x64.msix`, built from the same commit. **Publish release** starts the Store workflow, which sends that package to [Partner Center](https://partner.microsoft.com/dashboard); a pre-release stays on GitHub. Microsoft certifies it, signs it and updates every Store install, usually within three business days. The Store page's texts and images stay as they are: change them in Partner Center. If the workflow fails because the version before is still in certification, run it again once that one is out.

   The package's identity lives in `src-tauri/store/AppxManifest.xml` and must match Partner Center's **Product identity** page. To try the package before a release, lay it out from a local build and register it (Windows **Developer Mode** must be on):

   ```powershell
   npm run tauri build
   src-tauri/store/pack.ps1 -LayoutOnly
   Add-AppxPackage -Register src-tauri\target\store\layout\AppxManifest.xml
   ```

## The sign-in to the Store

The Store workflow stores no password: Microsoft Entra trusts the token GitHub gives to its `microsoft-store` environment. It is set up once:

1. In Partner Center, **Account settings** › **Tenants**: create a Microsoft Entra ID, or associate one.
2. In [Entra](https://entra.microsoft.com), **App registrations** › **New registration**. In the app, **Certificates & secrets** › **Federated credentials** › **Add credential** › **GitHub Actions deploying Azure resources**: organization `Rateur` (`71567353`), repository `sumi` (`1455775137`), entity type **Environment**, environment `microsoft-store`.
3. In Partner Center, **Account settings** › **User management** › **Microsoft Entra applications**: add that app with the **Developer** role: it can submit apps, and nothing else in the account.
4. In the repository's **Settings** › **Secrets and variables** › **Actions** › **Variables**: `STORE_TENANT_ID`, `STORE_CLIENT_ID` and `STORE_SELLER_ID` (the Seller ID, in Partner Center's **Legal info**). None is a secret.

To check it, run the Store workflow by hand from the **Actions** tab: it signs in, finds Sumi and sends nothing.
