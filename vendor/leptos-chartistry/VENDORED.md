# leptos-chartistry 0.1.7 — copie locale

- **Origine** : crate `leptos-chartistry` 0.1.7 publiée sur crates.io —
  https://crates.io/crates/leptos-chartistry/0.1.7
  (dépôt : https://github.com/feral-dot-io/leptos-chartistry)
- **Licence** : MPL-2.0 (https://mozilla.org/MPL/2.0/) — inchangée, s'applique aux fichiers de ce
  dossier uniquement.
- **Seule modification** : `Cargo.toml`, dépendance `leptos-use` passée de `0.12` à `0.13`.
  Aucun fichier source (`src/`) n'est modifié.
- **Pourquoi** : 0.1.7 est la dernière version compatible Leptos 0.6 (la 0.2 cible Leptos 0.7),
  mais `leptos-use` 0.12 fige `wasm-bindgen = "=0.2.93"` et `web-sys = "=0.3.70"`, incompatibles
  avec le reste du projet (wasm-bindgen 0.2.121). `leptos-use` 0.13 cible toujours Leptos 0.6 sans
  figer ces versions, et son API utilisée par chartistry est identique.
- **Branchement** : `[patch.crates-io]` dans le `Cargo.toml` racine du workspace.
- **À supprimer** lors du passage à Leptos 0.7 (utiliser alors `leptos-chartistry` 0.2 depuis
  crates.io).
