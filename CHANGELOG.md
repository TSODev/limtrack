# Changelog

Toutes les modifications notables de ce projet sont documentées ici.

Format basé sur [Keep a Changelog](https://keepachangelog.com/fr/1.0.0/).

---

## [Unreleased]

### Supprimé
- **Infisical** : intégration retirée — `secrets.rs` réduit à `dotenvy::dotenv()`. Les secrets sont désormais gérés exclusivement via `.env` (VPS OVH : `/opt/limtrack/.env`, dev local : `.env` racine). Railway étant résilié, `INFISICAL_TOKEN` n'était plus injecté nulle part.

### Infra
- **Railway + NeonDB résiliés** (2026-06-13) — infrastructure entièrement sur OVH VPS depuis v1.2.0. Nettoyage du code : `railway.json` supprimé, toutes les mentions Railway/NeonDB remplacées.
- **Backup OVH quotidien activé** — double protection : `pg_dump` cron 2h + snapshot VPS OVH automatique.
- **`docker-compose.yml` resynchronisé avec la prod** (2026-09-16) — le service `postgres` du VPS avait un mapping de port `127.0.0.1:5432:5432` ajouté manuellement, jamais reporté dans le dépôt. Repéré en configurant un accès direct (tunnel SSH) à la base pour un outil d'administration externe (`rowdy-db`).
- **Migration 022 — `vehicle_access` désynchronisé entre prod et dépôt versionné** (2026-09-16) : la prod avait un trigger `trg_auto_grant_owner` (accorde automatiquement le rôle `owner` à la création d'un véhicule) et deux colonnes d'audit (`granted_by`, `granted_at`) ajoutés manuellement à un moment non documenté, absents de toute migration et de la base de dev locale. Formalisés dans `022_vehicle_access_audit_and_trigger.sql` — sans effet sur la prod (déjà dans cet état), nécessaire pour tout autre environnement (dev local, CI). Repéré en réappliquant `seed_appstore_review.sql` sur la prod : l'insertion explicite des accès `owner` du seed n'avait inséré qu'1 ligne sur 6 attendues (les 5 autres déjà créées par le trigger). Corrige au passage une note erronée de `CLAUDE.md` qui affirmait qu'aucun trigger de ce type n'existait (vérifié uniquement sur la base locale à l'époque).

### Données de démo
- **`seed_appstore_review.sql` mis à jour et complété** (2026-09-16) — dates rafraîchies (décalage uniforme +105j pour préserver tous les scénarios relatifs : LOA "expire dans 28 jours", véhicule expiré, etc.) ; ajout de voyages planifiés et d'un carnet d'entretien complet (3 statuts prevu/devis/realise) sur le véhicule vitrine AR-001-AA. Un bug corrigé au passage : `contracts_insurance.km_start` d'AR-001-AA (20 000) était très inférieur au kilométrage réel à la date de début du contrat (~27 800), gonflant artificiellement la consommation annuelle apparente et déclenchant un faux `overage_risk`. Revérifié de bout en bout via l'API (contrats, `maintenance-status`, `usage-forecast`, `trips`) après correctif. Le script insère désormais aussi explicitement les accès `owner` (ceinture et bretelles avec le trigger de la migration 022, nécessaire pour tout environnement sans ce trigger).

---

## [1.6.1] iOS — Approuvée sur l'App Store le 2026-12-06 (build 1.6.1)

Soumise et approuvée le 2026-12-06 (tag `v1.6.1`, release GitHub « LimTrack 1.6.1 — Publication App Store iOS »). Première version iOS depuis la 1.5.22 : elle contient toutes les évolutions web de [1.5.23] à [1.6.1] ci-dessous (graphique kilométrique interactif, widget compact, cartes du tableau de bord cliquables, correctifs).

### Modifié
- **iOS 15.0 minimum** (auparavant 14.0) — `tauri.conf.json` (`bundle.iOS.minimumSystemVersion`), `project.yml`, `project.pbxproj`. Anticipe l'obligation iOS 15 annoncée par Transporter (avertissement 90068) pour le printemps 2027.
- **Version du bundle iOS 1.5.22 → 1.6.1** (`tauri.conf.json`, `Info.plist`).

### Corrigé
- **Déclaration de chiffrement manquante dans le build** — `ITSAppUsesNonExemptEncryption = false` s'était perdue lors d'une régénération de `project.yml`, et App Store Connect a bloqué la soumission (« Les attestations pour l'exportation de ce build sont manquantes »). La clé est désormais déclarée dans `frontend/src-tauri/Info.ios.plist`, que Tauri fusionne dans l'`Info.plist` généré, et directement dans `gen/apple/app_iOS/Info.plist`.

### Données de démo
- **`seed_appstore_review.sql` rafraîchi** pour le compte de review `apple.reviewer` (dates décalées uniformément de +81 jours, `REFERENCE_TODAY` 2026-09-16 → 2026-12-06, scénarios relatifs préservés).

---

## [1.6.1] — 2026-12-05

### Modifié
- **Graphique kilométrique plus lisible, surtout sur mobile** (retour de test Samsung Internet) — unité « km » affichée une seule fois au-dessus de l'axe, graduations sans unité (« 46 000 ») et compactes sous 640px (« 46k ») : la zone de tracé passe de 212 à 268px de large à 390px (+26 %), de 182 à 238px à 360px (+31 %). L'infobulle garde les valeurs complètes. Marge intérieure de la carte réduite sur mobile (16 → 12px).
- **Lignes de séparation discrètes** — points espacés en gris moyen semi-transparent (au lieu de lignes pleines), axe du bas et libellés assortis, trait vertical de l'axe Y supprimé. Compromis clair/sombre : reste discret quand le navigateur assombrit la page (mode sombre Samsung Internet / Chrome Android — l'app n'a pas de thème sombre propre).

---

## [1.6.0] — 2026-12-05

### Ajouté
- **Graphique kilométrique interactif (onglet Kilométrage)** — relevés réels, trajectoire idéale du contrat actif et projection voyages inclus, avec axes gradués (km et dates en français), légende et infobulle au survol/toucher (valeurs des trois courbes à la date la plus proche). Axe des km calé sur les limites du contrat (km de début → plafond) ± 5 % du kilométrage autorisé, élargi si un dépassement est projeté. Bibliothèque `leptos-chartistry` 0.1.7 (SVG réactif, 100 % Rust), embarquée en copie locale dans `vendor/` (cf. `vendor/leptos-chartistry/VENDORED.md`). Coût : ~+110 Ko de WASM compressé (Brotli).
- **Widget Kilométrage du tableau de bord refait** sur le même composant en version compacte : période du contrat actif, bornes km et dates de début/fin, légende, badge position vs trajectoire idéale — sans infobulle (la carte entière est cliquable). Remplace l'ancien SVG écrit à la main (étiré, épaisseur de trait variable selon la largeur).
- **Cartes du tableau de bord cliquables** (Kilométrage, Contrats, Capacité kilométrique, Entretien) — un clic n'importe où sur la carte ouvre l'onglet correspondant (auparavant uniquement le titre). Les boutons « + LOA » / « + Assurance » du widget Contrats restent indépendants.

### Corrigé
- **Trajectoire idéale du widget Kilométrage fausse pour un contrat LOA** — tracée jusqu'au `km_allowed` brut au lieu de `km_start + km_allowed` (valeur relative, cf. piège documenté dans `CLAUDE.md`) ; idem pour le badge « au-dessus / en dessous de la trajectoire idéale ». Ex. AR-001-AA : plafond affiché ~30 000 km au lieu de 42 000.
- **Libellé du haut de l'ancien widget** — affichait l'étendue (max − min) au lieu du maximum.
- **Version affichée (À propos, accueil) fausse sur tout build local** — `frontend/build.rs` prenait le dernier tag git (`v1.5.22`, tag de soumission iOS) en priorité sur `Cargo.toml` ; l'accueil affichait même `vv1.5.22`. Le web en production n'était pas touché (CI sans tags → repli sur `Cargo.toml`), mais le prochain build iOS l'aurait été. `build.rs` supprimé : la version vient désormais uniquement de `Cargo.toml` (`CARGO_PKG_VERSION`).

---

## [1.5.23] — 2026-12-05

### Corrigé
- **Erreur 500 à la création d'un véhicule** (commit `da15293`, backend uniquement, web et iOS concernés) — le trigger `trg_auto_grant_owner` (migration 022) insère déjà l'accès `owner` dans `vehicle_access` au sein de la même transaction ; l'insert explicite de `create_vehicle`, dépourvu de `ON CONFLICT`, violait la clé unique `(vehicle_id, user_id)` → rollback complet, véhicule non créé. Ajout de `ON CONFLICT (vehicle_id, user_id) DO NOTHING` et journalisation de l'erreur SQL (auparavant ignorée silencieusement). Aucune évolution de l'app iOS nécessaire (contrat d'API inchangé).

---

## [1.5.22] — 2026-09-16

### Ajouté
- **Statut d'une entrée d'entretien** (`prévu` / `devis` / `réalisé`, migration 021) — permet de noter une intervention à l'avance sans fausser l'échéance calculée : seul le statut "réalisé" compte pour déterminer la dernière intervention d'un type ("prévu" et "devis" sont ignorés par ce calcul). Statut choisi explicitement par l'utilisateur (jamais déduit du coût, un devis a aussi un prix). Bouton rapide "Marquer réalisé" sur les entrées non finalisées.

---

## [1.5.21] — 2026-09-16

### Ajouté
- **Modification d'une entrée d'entretien** : bouton "Modifier" sur chaque ligne de l'historique — permet de saisir rapidement une intervention prévue (ex. "Vidange" avec date/km approximatifs) puis de revenir corriger le prix et la date exacts une fois la facture en main. `PATCH /api/vehicles/:id/maintenance-entries/:entry_id`, mêmes champs et validation que la création. Les pièces jointes restent gérées séparément (non concernées par ce formulaire).

---

## [1.5.20] — 2026-09-16

### Corrigé
- **Badge de statut du contrat d'assurance en anglais** ("Active" au lieu de "Actif") — repéré lors d'une session de test complète de l'app. Le contrat LOA affichait déjà correctement "Actif" ; seule la carte assurance (`ContractInsuranceCard`, écran et export PDF) avait le libellé non traduit.

---

## [1.5.19] — 2026-09-16

### Ajouté
- **Dashboard admin — support véhicule par immatriculation** : nouvel onglet "Véhicules" — recherche/sélection dans la liste complète des véhicules, puis résumé lecture seule (identité, contrats actifs, dernier kilométrage, statut entretien, date de dernière activité). Deux endpoints admin dédiés (`GET /api/admin/vehicles`, `GET /api/admin/vehicles/:id/summary`), aucune modification du contrôle d'accès `vehicle_access` existant.

---

## [1.5.18] — 2026-09-16

### Corrigé
- **Padding vertical du modal "Nouvel entretien"** : le contenu touchait un peu trop le haut/bas du modal depuis le redesign du sélecteur en deux étapes (v1.5.13/v1.5.14) — ajout de `py-4` sur le conteneur de contenu du composant `Modal` partagé (`maintenance_list.rs`).

---

## [1.5.17] — 2026-09-16

### Corrigé
- **Recommandation "jours sans utiliser le véhicule" incohérente** : pouvait afficher un nombre de jours supérieur au temps réellement restant jusqu'à l'échéance (ex. "149 jours" alors qu'il n'en restait que 107) — repéré par un utilisateur sur un cas réel où le dépassement provenait majoritairement de voyages planifiés plutôt que du rythme de conduite habituel (arrêter de rouler normalement ne suffit alors pas à combler l'écart). La recommandation n'est désormais affichée que lorsqu'elle est réellement réalisable (≤ jours restants) ; sinon seule la réduction quotidienne à répartir reste affichée.

---

## [1.5.16] — 2026-09-16

### Changé
- **Message "Indisponible à partir du..." clarifié** : affiche désormais explicitement la date de fin ("Du 12 déc. 2026 au 1 janv. 2027 (fin de contrat)") plutôt qu'un simple nombre de jours ambigu — un utilisateur a fait remarquer qu'on ne pouvait pas déduire facilement si "71 j" signifiait une indisponibilité temporaire ou la durée jusqu'à l'échéance (c'est cette seconde interprétation qui est correcte : au rythme actuel, le dépassement ne se résorbe jamais tout seul).

### Ajouté
- **Recommandations de récupération de trajectoire** : le widget "Capacité kilométrique" affiche maintenant, en cas de dépassement prévisible, la réduction quotidienne nécessaire ("Rouler X km/jour de moins sur le reste de la période") et l'équivalent en jours sans utiliser le véhicule ("...ou l'équivalent de Y jours"). Nouveaux champs `unavailable_until`, `recommended_daily_reduction_km`, `recommended_days_off` sur `usage-forecast`, dérivés de la même simulation jour par jour que le calcul existant (pas une approximation séparée).

---

## [1.5.15] — 2026-09-16

### Ajouté
- **Clôturer un voyage planifié** : nouveau champ `completed` sur `planned_trips` (migration 020), marqué manuellement via un bouton "Marquer réalisé"/"Marquer non réalisé" directement sur la carte du voyage (`trip_list.rs`) — badge "✅ Réalisé" affiché quand actif. Purement informatif : n'affecte jamais la projection `usage-forecast`, qui exclut déjà automatiquement toute occurrence passée (réalisée ou non).

---

## [1.5.14] — 2026-09-15

### Corrigé
- **Sélecteur de type illisible sur mobile** : le layout en ligne (catégorie / type / "+ Ajouter") compressait le `<select>` du type à quelques caractères de large sur un petit écran. Passage en colonne (empilé pleine largeur) sous le seuil `md`, toujours en ligne au-dessus — signalé par l'utilisateur.

---

## [1.5.13] — 2026-09-15

### Changé
- **Redesign du sélecteur de types d'entretien** : la checklist toujours dépliée (~7 catégories, une quarantaine d'items) rendait le formulaire "Nouvel entretien" extrêmement long — même avec l'en-tête/pied fixes du fix v1.5.12, le vrai problème était la longueur du formulaire, pas le scroll. Remplacée par un sélecteur en deux étapes : choisir une catégorie, choisir un type dans cette catégorie, "+ Ajouter" — les items sélectionnés s'affichent en dessous sous forme de puces retirables (✕), disparaissent des options tant qu'ils sont sélectionnés. Le modal tient désormais sur un seul écran sans scroll dans la plupart des cas. Suggéré par l'utilisateur.
- Refactor interne : logique de calcul des catégories/items disponibles extraite en fonctions pures (`compute_categories`, `compute_items_for_category`) et exposée via `create_memo` (plutôt que des closures brutes, qui ne compilaient pas dans plusieurs slots réactifs — `Memo` est `Copy` et réutilisable librement).

---

## [1.5.12] — 2026-09-15

### Corrigé
- **Modal d'entretien impossible à fermer une fois scrollé** : le titre/bouton ✕ et les boutons Annuler/Enregistrer faisaient partie du contenu scrollable du modal (`Modal`/`ModalActions`, `maintenance_list.rs`) — ils défilaient hors champ dans un formulaire long (ex. la checklist de types dans "Nouvel entretien"), laissant l'utilisateur sans moyen visible de fermer ou valider sans remonter tout en haut. Signalé via capture d'écran (desktop) après le fix v1.5.8 (scroll tactile), qui n'était probablement pas la vraie cause. En-tête et pied du modal fixés (`sticky top-0` / `sticky bottom-0`), seul le contenu central défile désormais. Vérifié via Chromium headless : après un scroll profond, ✕ et "Enregistrer" restent visibles, et fermer depuis cet état fonctionne.

---

## [1.5.11] — 2026-09-15

### Ajouté
- **Impression PDF du carnet d'entretien** : chaque fiche individuelle (bouton 🖨 dans l'historique) et le carnet complet du véhicule (bouton "🖨 Imprimer le carnet" — types avec statut/échéance + historique complet) peuvent être imprimés/exportés en PDF via le dialogue d'impression du navigateur. Les photos de facture jointes sont intégrées directement dans le document (les PDF joints sont listés par nom, non intégrables sans bibliothèque dédiée côté client).
- Nouveau pattern d'impression (`print_html_in_iframe`, `maintenance_list.rs`) : `<iframe>` caché (`srcdoc`) + `window.print()` sur son propre `contentWindow`, plutôt que `window.open(url, "_blank")` (pattern existant de `contract_list.rs`/`fleet.rs`) — évite le risque de fermeture d'app sur mobile en PWA standalone. Piège rencontré et corrigé : un `<iframe>` peut déclencher `load` deux fois, faisant paniquer un `Closure::once` ("FnOnce called more than once") — remplacé par une garde d'idempotence.

---

## [1.5.10] — 2026-09-15

### Ajouté
- **Section "Fonctionnalités" sur la page À propos** : description rapide des voyages planifiés et du carnet d'entretien (multi-points, photos de facture), en plus des fonctionnalités déjà existantes (kilométrage, contrats, partage, export).

---

## [1.5.9] — 2026-09-15

### Ajouté
- **Numéro de version sur la page d'accueil** (avant connexion) : footer `© 2026 TSODev · LimTrack · v{APP_VERSION}`, à côté du copyright, en plus de la page "À propos" déjà existante.

---

## [1.5.8] — 2026-09-15

### Corrigé (non confirmé — en attente de retour terrain)
- **Scroll tactile bloqué en PWA Android installée** : signalé sur Samsung (mode standalone, "rien ne bouge du tout"). Non reproduit via Chromium headless + émulation tactile (Galaxy S24, geste réel simulé via CDP), qui fonctionne correctement. Ajout défensif de `overscroll-contain touch-pan-y` sur les conteneurs scrollables des modaux d'entretien (`Modal`, `ViewerModal`) — pattern standard pour ce symptôme, sans effet de bord si ce n'était pas la cause.

---

## [1.5.7] — 2026-09-15

### Corrigé
- **Fermer une pièce jointe fermait l'application sur mobile** : la visualisation d'un document attaché à une fiche d'entretien passait par `window.open(url, "_blank")`. Sur mobile, notamment en PWA installée (mode standalone), `"_blank"` navigue souvent dans la **même fenêtre** au lieu d'ouvrir un nouvel onglet — fermer la vue résultante fermait alors l'app entière, faute de page app à laquelle revenir. Remplacé par un visualiseur intégré à l'app (`ViewerModal` — image via `<img>`, PDF via `<iframe>`, fallback "Télécharger" pour les autres types), qui ne quitte jamais la SPA. Vérifié via Chromium headless (aucune navigation, aucun `window.open`, app toujours vivante après fermeture).

---

## [1.5.6] — 2026-09-15

### Corrigé
- **Bouton d'ajout de facture peu visible** : le champ `<input type="file">` du formulaire d'entretien ne s'appuyait que sur le style natif du bouton de sélection (classes Tailwind `file:*`), rendu trop discret pour ressembler à un bouton cliquable selon les navigateurs. Remplacé par un input caché déclenché par un vrai bouton stylé (cohérent avec les autres boutons de l'app), via `NodeRef` + `set_timeout`.
- **Panique wasm-bindgen au clic** ("closure invoked recursively or after being dropped") : le premier essai appelait `.click()` sur l'input caché de façon synchrone dans le `on:click` du bouton, ce qui réentre dans le closure d'event delegation de Leptos encore actif pour ce même clic. Corrigé en différant l'appel via `set_timeout(..., Duration::ZERO)`. Repéré et vérifié via Chromium headless (Playwright).

---

## [1.5.5] — 2026-09-15

### Corrigé
- **Modal "Nouvel entretien" non scrollable** : la liste de cases à cocher des types (`EntryModal`, `maintenance_list.rs`) avait son propre scroll interne (`max-h-56 overflow-y-auto`) imbriqué dans le scroll du modal. Avec le curseur positionné sur cette liste — la zone la plus visible à l'ouverture —, la molette ne faisait défiler que la petite liste interne tant qu'elle n'avait pas atteint sa propre limite, donnant l'impression que le modal entier était bloqué (champs Date/Km/Coût et bouton Enregistrer inatteignables). Retrait du scroll imbriqué : la liste s'étend maintenant naturellement dans l'unique scroll du modal (`max-h-[90vh] overflow-y-auto`). Reproduit et vérifié via Chromium headless (Playwright) avant/après correctif.

---

## [1.5.4] — 2026-09-15

### Corrigé
- **Véhicules orphelins à la création** : `create_vehicle` n'a jamais inséré la ligne `vehicle_access` du propriétaire depuis son tout premier commit — un véhicule créé via `POST /api/vehicles` était invisible dans la liste (`list_vehicles` fait un `JOIN`, pas un `LEFT JOIN`, sur `vehicle_access`) et inutilisable pour kilométrage/contrats/entretien/voyages, tous vérifiant l'accès exclusivement via cette table. La limite de 10 véhicules actifs par propriétaire n'était par conséquent jamais atteinte non plus (compteur toujours à 0). Fix : insertion `vehicles` + `vehicle_access` dans la même transaction. Migration `019` : backfill idempotent pour les véhicules déjà en base.

---

## [1.5.3] — 2026-09-15

### Ajouté
- **Entretien multi-points** : une fiche d'entretien peut désormais couvrir plusieurs types à la fois (ex. une révision = vidange + filtre à air + filtre à huile en une seule entrée, une seule facture, un seul jeu de photos). Le sélecteur "Type" devient une liste de cases à cocher (vos types + catalogue générique par catégorie), avec un champ libellé toujours disponible (requis seulement si aucun type n'est coché). Migration `018` — nouvelle table `maintenance_entry_types` (many-to-many, `ON DELETE CASCADE` des deux côtés), remplace la colonne mono-type `maintenance_entries.maintenance_type_id` (supprimée). `GET .../maintenance-status` propage désormais la date de dernière intervention à chacun des types couverts par une même entrée.
- **Compression des photos avant envoi** : les photos de facture sont redimensionnées (1920px max) et ré-encodées en JPEG (qualité 0.75) côté client via `<canvas>` avant l'upload — réduit typiquement une photo de smartphone de plusieurs Mo à quelques centaines de Ko. Les fichiers déjà petits (< 300 Ko) ou les PDF ne sont pas touchés ; l'original est conservé si la compression n'apporte aucun gain.

---

## [1.5.2] — 2026-09-15

### Ajouté
- **Pièces jointes sur les fiches d'entretien** : jusqu'à 5 fichiers par fiche (photo prise directement via `capture="environment"`, ou fichier existant — JPEG/PNG/WebP/PDF, 8 Mo max chacun). Stockage sur disque du VPS (`docker-compose.yml` — volume `./uploads:/app/uploads`, persistant entre redéploiements), migration `017` — table `maintenance_attachments`. Nouveau `backend/src/attachments_handler.rs` : upload multipart (`POST .../maintenance-entries/:id/attachments`, limite de corps dédiée à 40 Mo via un routeur imbriqué, indépendante des 64 Ko globaux), liste, téléchargement (`GET .../attachments/:id`), suppression. Supprimer une fiche ou une pièce jointe nettoie aussi le fichier sur disque (la CASCADE SQL ne fait que la base).

---

## [1.5.1] — 2026-09-15

### Ajouté
- **Catalogue générique d'entretien** : le sélecteur "Type" du formulaire d'ajout d'entretien propose désormais, en plus des types déjà créés, une vingtaine d'items génériques regroupés par catégorie (Général, Pneumatiques & Freinage, Carrosserie, Mécanique moteur, Mécanique de transmission, Vitrage, Électrique), filtrés selon la motorisation du véhicule si elle est renseignée. Sélectionner un item périodique l'instancie automatiquement comme type réutilisable pour le véhicule ; un item ponctuel (Pneus, Essuie-glaces, Réparation carrosserie...) log directement une entrée sans créer de type. Catalogue statique embarqué (`frontend/src/components/maintenance/catalog.rs`), aucune API constructeur utilisée.
- **Motorisation du véhicule** : nouveau champ `fuel_type` (thermique/électrique/hybride, optionnel) renseignable à la création d'un véhicule. Migration `016`. Sans valeur (cas de tous les véhicules existants), le catalogue générique reste affiché en entier avec une étiquette par item.

---

## [1.5.0] — 2026-09-15

### Ajouté
- **Carnet d'entretien** : nouvel onglet "Entretien" par véhicule. Types de maintenance récurrents (label + intervalle km et/ou mois, ex. "Vidange tous les 15 000 km ou 12 mois") avec deux valeurs par défaut pré-remplies à la création d'un véhicule (Vidange, Contrôle technique), éditables/supprimables. Journal des interventions (date, km au compteur, coût, garage, notes) — utilisable avec un type existant ou en entrée libre ("Autre"). Migration `015` — tables `maintenance_types` et `maintenance_entries` (`ON DELETE SET NULL` sur le type pour préserver l'historique si le type est supprimé). Nouveau `backend/src/maintenance_handler.rs`.
- **Prochaine échéance estimée** : `GET /api/vehicles/:id/maintenance-status` calcule, pour chaque type actif, la date/km de la prochaine échéance à partir du rythme moyen de tout l'historique kilométrique du véhicule (`estimate_date_for_km`, indépendant des contrats) et signale un statut "en retard" (dépassement km ou date). Widget dashboard `MaintenanceWidget` affichant l'échéance la plus urgente.
- Pas d'API constructeur utilisée (aucune n'existe en accès public/gratuit couvrant le marché européen) — intervalles déclarés par l'utilisateur.

---

## [1.4.0] — 2026-09-14

### Ajouté
- **Planification de voyages futurs** : nouvel onglet "Voyages planifiés" par véhicule — trajets ponctuels ou récurrents (quotidien / hebdomadaire avec jours de semaine / mensuel avec jour du mois) avec km estimé. Migration `014` — table `planned_trips`. Nouveau `backend/src/trips_handler.rs` : CRUD (`GET/POST/PATCH/DELETE /api/vehicles/:id/trips`) et moteur d'expansion des occurrences (calcul à la demande, sans job cron).
- **Projection d'usage future** : `GET /api/vehicles/:id/usage-forecast` combine le rythme de consommation réel (km/jour) et les voyages planifiés pour estimer le km/jour encore disponible et la date à partir de laquelle le plafond LOA/assurance serait dépassé (`unavailable_from` / `unavailable_days`). Widget dashboard `TripsWidget`.
- **Courbe de progression enrichie** (`mileage_widget.rs`) : la trajectoire idéale (pointillé gris) va désormais jusqu'à la fin du contrat au lieu de s'arrêter à aujourd'hui (correctif) ; nouvelle projection avec voyages planifiés superposée (pointillé violet) ; repères min/max km et dates début/aujourd'hui/fin affichés sous le graphique (taille alignée sur la légende, `text-xs text-gray-400`).

### Modifié
- **Application gratuite pour tout le monde** : le système de licence/essai est désactivé (le code est conservé, réversible via une constante). Backend : `LICENSE_ENFORCEMENT_ENABLED = false` dans `license_middleware.rs` (plus de 402, plus d'emails d'expiration). Frontend : `LICENSE_ENABLED = false` dans `config.rs` masque la section Licence du profil, le modal de période d'essai, la section "Licence gratuite" de la page À propos, l'alerte d'expiration dans la cloche de notifications, et met à jour la FAQ et la page `/request-license` en conséquence.
- **Widget "Capacité kilométrique"** (ex-"Voyages planifiés" sur le dashboard) : renommé pour refléter son contenu (km disponibles, pas la liste des voyages) ; affiche désormais 3 tuiles (par jour / par semaine / par mois) au lieu d'un seul chiffre.
- **Distinction des libellés de projection** : le widget "Contrat actif" précise "(rythme actuel)" — calcul basé uniquement sur l'historique de conduite, sans les voyages planifiés — pour ne pas être confondu avec la date d'indisponibilité du widget "Capacité kilométrique", qui elle inclut les voyages planifiés ("voyages inclus").
- **Bouton d'accueil** : "Commencer gratuitement" → "Créer un compte" (plus explicite).

### Corrigé
- **Rate limiter en 500 sans `X-Forwarded-For`** : `SmartIpKeyExtractor` (tower_governor) ne pouvait jamais retomber sur l'IP de connexion réelle (`ConnectInfo` absent), provoquant un 500 "Unable To Extract Key!" sur login/register dès que Cloudflare ne transmettait pas le header (accès direct au VPS, health-checks). `axum::serve` utilise désormais `into_make_service_with_connect_info::<SocketAddr>()`.
- **Fausse alerte d'indisponibilité dans `usage-forecast`** : le seuil de déclenchement de `unavailable_from` additionnait à tort `km_start` à `km_consumed` (déjà relatif) avant de comparer à `km_allowed` (lui aussi relatif), déclenchant l'alerte dès le premier jour pour tout véhicule avec un `km_start` non nul à la souscription du contrat — donc quasiment tous les cas réels. Repéré en production sur un contrat assurance réel (`km_start = 34800`), masqué en test local par un `km_start = 0`. `km_per_day_available` n'était pas affecté (formule déjà correcte).

---

## [1.3.2] iOS — Publié sur l'App Store le 2026-06-13 (build 1)

### Corrigé
- **Race condition au premier lancement iOS** : `fetch_profile_flags` et `POST /api/ios/activate` tournaient en parallèle au chargement de `mainpage`. Le fetch pouvait lire `is_ios=false` en base (avant que l'activation ne mette à jour la DB) et écraser `limtrack_is_ios="1"` avec `"0"` dans le localStorage, déclenchant le modal d'essai et affichant les sections Licence/Dons dans la page À propos. Fix : en contexte Tauri, le fetch de profil n'écrit jamais `"0"` pour `limtrack_is_ios` et ne déclenche jamais le modal d'essai, quelle que soit la réponse du serveur.
- **Modal "période d'essai" affiché à tort** : le popup s'affichait dès que le flag `limtrack_trial_notice_shown` était absent du localStorage, indépendamment du statut de licence réel. `fetch_profile_flags` appelle désormais aussi `GET /api/profile/license` et retourne `is_trial_only` — le modal n'apparaît que si `status == "trial"`. Un compte avec une licence active (même sur un nouveau navigateur) ne le verra plus jamais.

### UX — Onboarding nouvel utilisateur
- **Écran d'accueil si aucun véhicule** : lorsqu'un utilisateur vient de s'inscrire (ou n'a aucun véhicule), la zone principale affiche un écran centré avec icône, message d'accueil et les deux boutons "Ajouter un véhicule" / "Rejoindre un véhicule partagé" — remplace un dashboard vide sans CTA. Sur mobile, la pill "Sélectionner un véhicule" est masquée pendant cet état. Signal `vehicles_loaded` dans `mainpage.rs` évite tout flash avant la fin du premier fetch. Composant `OnboardingEmpty` réutilise `AddVehicleButton` et `JoinVehicleButton` existants.
- **États vides enrichis** : l'onglet "Contrats" explique désormais la différence LOA / Assurance quand aucun contrat n'est enregistré (visible owner/editor uniquement). L'onglet "Kilométrage" explique que le relevé alimente tous les contrats actifs du véhicule.

### UX iOS
- **Pages `/privacy` et `/support`** : bouton "Fermer ✕" remplace le lien "Accueil" — empêche les utilisateurs iOS d'accéder à l'app web depuis ces pages. En contexte Tauri : `__TAURI_INTERNALS__.invoke('exit', {exitCode:0})`. En Safari : `window.close()` (best-effort). `padding-top: var(--nav-top)` ajouté sur `/privacy` (manquant). Import `leptos_router` supprimé de `privacy.rs`.

---

## [1.3.1] iOS — APPROUVÉ App Store le 2026-06-11 (build 2)

Contient tout [1.3.0] plus le correctif ci-dessous (commit omis lors de la soumission, rattaché rétrospectivement).

### Corrigé
- **Flash du modal "période d'essai" au premier lancement iOS** : lors de l'activation (`POST /api/ios/activate`), `localStorage["limtrack_is_ios"]` est écrit immédiatement et les signaux Leptos `set_is_ios_user` / `set_show_trial_modal` sont mis à jour en live — le modal disparaît sans rechargement de page.

---

## [1.3.0] iOS — 2026-06-11 (build 4) — soumis le 2026-06-11

Resoumission App Store suite refus Apple Guideline 2.1b (information complémentaire requise sur la "licence complémentaire"). Contient toutes les évolutions post-1.2.0.

### Ajouté
- **Navigation depuis les widgets** : clic sur le titre "Kilométrage" → onglet Kilométrage, clic sur "Contrats actifs" → onglet Contrats. Titre cliquable avec chevron › et hover indigo.
- **Indicateur statut contrats sur les cartes véhicule** : badge coloré affiché à droite de chaque carte — vert "Actif", amber "Risque", rouge "Dépassé". Calculé en temps réel par sous-requête SQL CASE sur `contracts_loa` et `contracts_insurance` (aucune migration). Champ `contract_status: Option<String>` ajouté au modèle `Vehicle` dans `common`. Couleurs et libellés alignés sur le dashboard.

### Corrigé
- **`contract_status` toujours vert** : la colonne `status` en base est statique (`'active'` par défaut, jamais mise à jour) — le CASE SQL comparait `status = 'exceeded'` sur une valeur toujours fausse. Remplacé par le calcul réel : `danger` si km consommés ≥ plafond, `warning` si expiration ≤ 30j ou projection km dépasse le plafond (même logique que le handler Rust), `ok` si contrat actif non dépassé.

### Refactoring
- **Vue SQL `v_contract_status`** (migration 012) : le calcul du statut des contrats (danger/warning/ok) est centralisé dans une vue PostgreSQL réutilisable. `vehicles_handler.rs` remplace les sous-requêtes CASE inline par un simple `LEFT JOIN public.v_contract_status`. Élimine la duplication entre `contracts_handler.rs` et `vehicles_handler.rs` ; source de vérité unique pour toute requête nécessitant le statut agrégé d'un véhicule.

### Dashboard administrateur v2

- **Page `/admin` — 5 onglets** : Aperçu, Utilisateurs, Licences, Flottes, Génération.
  - **Onglet Aperçu** : 6 cartes stats cliquables (total utilisateurs, en essai, actifs, expirés, véhicules actifs, demandes de licence) — clic → navigation directe vers l'onglet correspondant avec filtre pré-rempli. Tableau de croissance hebdomadaire sur 12 semaines avec mini-barres proportionnelles (indigo = users, amber = véhicules).
  - **Onglet Utilisateurs** : filtres texte (nom/email) + 4 boutons statut (tous/essai/actif/expiré) client-side, badge compteur résultats. Édition inline par ligne : username, email, type de licence (personal/fleet), is_ios, is_admin, access_expires_at. Boutons Save/Cancel par ligne.
  - **Onglet Licences / Flottes** : filtres texte.
- **`GET /api/admin/growth`** : croissance hebdomadaire utilisateurs + véhicules sur 12 semaines (`date_trunc('week', created_at)`). Retourne `{"users": [...], "vehicles": [...]}` avec `week` et `count` par point.
- **`PATCH /api/admin/users/:id`** : édition admin de tous les champs éditables — username (unicité vérifiée), email (unicité vérifiée), is_admin, is_ios, license_type, access_expires_at. Payload partiel (champs `None` ignorés).
- **`POST /api/admin/assign-license`** : assigne un jeton existant (non utilisé) à un compte par email. Vérifie que le jeton n'est pas déjà consommé, calcule la nouvelle expiration, met à jour `users.license_type`.
- **`POST /api/admin/notify-expiry`** : déclenche manuellement les emails d'expiration de licence (même logique que la tâche de fond 8h UTC, anti-doublon 24h). Nécessite `RESEND_API_KEY`.
- **`POST /api/admin/broadcasts`** : crée un message broadcast en base (message, durée en jours, `exclude_ios`). Visible dans l'application via `GET /api/broadcasts/active`.
- **`GET /api/admin/stats`** : ajout `total_vehicles` (nombre de véhicules actifs non archivés).
- **Migration `013`** : colonne `license_type TEXT NOT NULL DEFAULT 'personal'` sur `users`. Backfill automatique depuis le dernier jeton utilisé par chaque utilisateur. `GET /api/profile/license` lit `license_type` directement depuis `users`. `POST /api/profile/redeem` met à jour `users.license_type` lors de l'activation d'un jeton.

### UX
- **Dates en français** : helper `format_date_fr()` ajouté dans `ui.rs` (trait `chrono::Datelike`). Toutes les dates affichées au format "9 juin 2030" au lieu de "2030-06-09". Appliqué dans les contrats LOA/assurance (widget dashboard + liste onglet) et les relevés kilométriques (widget + liste).
- **Indicateurs contrats LOA/assurance** : km estimés à l'échéance et date limite affichés en grille 2 colonnes avec `bg-white/60` dans le widget dashboard — plus lisibles que des lignes de texte.
- **Avatar marque sur les cartes véhicule** : initiale de la marque dans un rond coloré (couleur déterministe par somme des octets du nom, modulo 9 teintes). Palette exclusivement froide (bleu/indigo/violet/teal…) pour ne pas interférer visuellement avec les badges statut contrats (rouge/amber/vert). Couleurs en inline styles pour éviter le purge Tailwind des classes dynamiques.

### Infrastructure
- **CI/CD backend** : `docker/setup-buildx-action` configuré avec `driver: docker` — évite le pull de `moby/buildkit` depuis Docker Hub (timeout réseau intermittent sur les runners GitHub Actions). Cache GHA retiré (incompatible avec ce driver).

- **Client HTTP partagé** : création de `frontend/src/api_client.rs` avec 8 fonctions publiques (`api_get`, `api_post`, `api_post_response`, `api_put`, `api_patch`, `api_patch_empty`, `api_delete`, `api_delete_body`). Supprime ~480 lignes de code dupliqué dans 10 fichiers (`contract_list`, `contract_widget`, `mileage_list`, `mileage_widget`, `vehicle_header`, `vehicle_list`, `join_vehicle_button`, `notification_bell`, `profile`, `fleet`). Une seule implémentation réseau, un seul endroit à maintenir.

## [1.2.0] iOS — 2026-06-09 (build 3) — soumis le 2026-06-09 à 18h51

Identifiant de soumission : `344008c4-5b12-42a4-8349-377cb3343074`

### Inclus depuis 1.1.0 (build 2)
- `GET /health` : endpoint monitoring avec check DB
- Notification bell : alerte licence masquée pour comptes iOS
- Inscription : notice "3 mois d'essai" masquée sur iOS
- Messages d'erreur formulaires : messages métier lisibles (parse_error_response centralisé)
- Page `/privacy` : hébergement mis à jour (VPS OVH, Gravelines)

---

### Ajouté
- **`GET /health`** : endpoint de monitoring hors middleware (pas d'auth, pas de check licence). Vérifie la connectivité DB (`SELECT 1`) — retourne `200 ok` si DB joignable, `503 db_error` sinon. Utilisé par Uptime Kuma (`http://backend:3000/health` en interne Docker).

### Corrigé
- **Page `/privacy`** : hébergement mis à jour — Railway + NeonDB remplacés par VPS OVH, datacenter de Gravelines (France).
- **Notification bell** : alerte d'expiration de licence masquée pour les comptes iOS (`is_ios = true`) — ces comptes ont un accès lifetime, l'alerte était affichée à tort. Détection via `localStorage["limtrack_is_ios"]`.
- **Messages d'erreur contrats** : `parse_error_response` corrigé — utilise désormais `resp.text()` + `serde_json::from_str` au lieu de `resp.json()` + `serde_wasm_bindgen`, plus fiable en WASM. Les erreurs 409 (chevauchement de dates LOA ou Assurance) affichent le message métier au lieu de "Erreur HTTP : 409".
- **Fallback messages d'erreur** : si le parsing JSON échoue, les codes HTTP courants affichent un message lisible — 409 → "Un contrat existe déjà sur cette période.", 402 → "Accès en lecture seule — licence expirée.", 403 → "Action non autorisée.", 404 → "Ressource introuvable.", 429 → "Trop de requêtes, réessayez dans quelques secondes."
- **Centralisation `parse_error_response`** : fonction déplacée dans `ui.rs` (partagée). Appliquée à tous les fichiers d'écriture : `contract_list`, `contract_widget`, `mileage_list`, `vehicle_header`, `profile`. Suppression de ~107 lignes de code dupliqué.
- **Inscription iOS** : notice "Période d'essai gratuite — 3 mois" et message de succès masqués sur iOS (`is_tauri()`) — les utilisateurs App Store ont un accès lifetime inclus.

---

## [1.2.0] — 2026-06-08

### Ajouté
- **Page `/support`** : page publique de support (sans authentification) avec FAQ, contact email et lien GitHub Issues. Répond à l'exigence Apple Guideline 1.5 (Support URL fonctionnelle).
- **Plaques multi-pays** : le formulaire d'ajout de véhicule supporte désormais les formats France, Belgique, Luxembourg et Suisse via un sélecteur de pays (🇫🇷🇧🇪🇱🇺🇨🇭) à gauche du champ. Formatage automatique adapté au pays choisi (`AA-000-AA` / `0-AAA-000` / `AA 0000` / `AA 000000`), placeholder, pattern HTML5 et texte d'aide réactifs.

### Sécurité — protections anti-flood
- **Rate limiting** : crate `tower_governor` (0.4), `SmartIpKeyExtractor` lit `X-Forwarded-For`/Cloudflare. Sous-routeur dédié sur les 5 routes publiques sensibles : **1 req/s, burst 5** — `/login`, `/register`, `/forgot-password`, `/reset-password`, `/license/request`.
- **Limite taille du corps** : `DefaultBodyLimit::max(64 Ko)` sur toutes les routes — bloque les requêtes surdimensionnées.
- **Validation longueur** : make/model (100 car.), plaque (20 car.), VIN (17 car.), username (50 car.), email (254 car.), mot de passe (1 000 car. max — protection DoS bcrypt), assureur (200 car.).
- **Limites métier** :
  - Max **10 véhicules actifs** par propriétaire (archivage pour libérer un slot)
  - Max **5 contrats LOA** et **5 contrats Assurance** par véhicule
  - Max **5 relevés kilométriques par jour** par véhicule
  - Max **1 500 km/jour de taux** entre deux relevés consécutifs (ex. 3 000 km sur 2 jours est accepté)
  - **Unicité des périodes LOA** : chevauchement interdit → `409 Conflict`
  - **Unicité des périodes Assurance** : chevauchement interdit → `409 Conflict`

### Ajouté — Renouvellement automatique des contrats Assurance
- **Champ `auto_renew`** sur `contracts_insurance` — migration `011` (`BOOLEAN NOT NULL DEFAULT FALSE`).
- **Tâche de fond** (8h UTC, quotidienne) : renouvelle automatiquement les contrats `auto_renew = true` dont l'échéance est dans ≤ 7 jours et qui n'ont pas encore de successeur (anti-doublon sur `start_date = old.end_date`).
  - Durée du nouveau contrat = durée de l'ancien (`signed_duration_since`)
  - `km_start` du nouveau contrat = dernier relevé kilométrique du véhicule
- **`POST /api/vehicles/:id/contracts/insurance/:contract_id/renew`** : déclenchement manuel immédiat. Renvoie `409` si un successeur existe déjà.
- **`PATCH /api/vehicles/:id/contracts/insurance/:contract_id`** : mise à jour du champ `auto_renew` uniquement.
- **Frontend** :
  - **Onglet Contrats** : toggle "Renouvellement automatique (J-7)" + bouton "Renouveler maintenant →" intégrés dans la carte contrat assurance (owner/editor uniquement) ; message d'erreur JSON affiché (ex. "Un contrat de renouvellement existe déjà")
  - **Dashboard** : badge ↻ en lecture seule (indicateur visuel discret, aucune action)
  - Checkbox `auto_renew` dans la modale de création d'un contrat assurance
  - `patch_json` helper + `parse_error_response` dans `contract_list.rs`

### Infrastructure
- **Migration OVH VPS** : backend et PostgreSQL migrés de Railway + NeonDB vers un VPS OVH auto-hébergé (Debian 12, 4 vCores / 8 Go RAM / 75 Go SSD, Gravelines — RGPD France).
  - Stack : Docker Compose + Caddy (TLS Let's Encrypt automatique) + GitHub Actions (CI/CD push-to-deploy)
  - `Dockerfile.vps` : image multi-stage `rust:slim` → `debian:bookworm-slim`, `SQLX_OFFLINE=true`
  - `docker-compose.yml` : postgres + backend + caddy + adminer + uptime-kuma
  - `scripts/setup-vps.sh` : provisionnement automatisé Debian 12
  - Adminer : accès BDD via tunnel SSH (`ssh -L 8080:localhost:8080 limtrack@164.132.40.109`)
  - Uptime Kuma : monitoring + alertes email Resend, accès via tunnel SSH (port 3001)
  - Backup BDD : `pg_dump` quotidien à 2h (cron), rétention 30 jours, `/opt/limtrack/backups/`
  - Secrets : `.env` sur VPS (sans Infisical), `DATABASE_URL` pointe sur postgres local
  - Frontend Cloudflare Pages : inchangé

### Ajouté
- **Broadcast messages** : système de messages ponctuels envoyés à tous les utilisateurs, affichés une seule fois après connexion (banner bas d'écran, auto-dismiss 10s + bouton ✕). Suivi par ID en localStorage.
  - `GET /api/broadcasts/active` — retourne le broadcast actif le plus récent, filtré selon `is_ios` si `exclude_ios = true`
  - Migration `010` : table `broadcasts (id, message, created_at, expires_at, exclude_ios)`
  - Flag `exclude_ios` : masque le message pour les comptes iOS App Store (conformité règle Apple 3.1.1 — pas de sollicitation de dons)
  - CLI `send-broadcast` : `--message`, `--days` (optionnel), `--exclude-ios`
- **`--help` sur tous les CLIs** : intégration de `clap` (derive API) sur `gen-tokens`, `assign-license`, `notify-expiry` et `send-broadcast`. Chaque CLI expose une description courte, une description longue et la liste des options typées.
- **`backend/src/bin/CLI.md`** : documentation complète des utilitaires — options, variables d'environnement, exemples de commandes et format de sortie.

---

## [1.1.3] — 2026-06-07

### Ajouté
- **Confirmation avant archivage** : un clic sur "Archiver" ouvre désormais une modale explicative avant de lancer l'opération. L'encadré rappelle que les données sont conservées et restent consultables dans la section "Archivés".

### Corrigé
- **Chevron section "Archivés"** : la flèche dépliante dans le panneau liste des véhicules était trop grande — réduite de `w-3.5 h-3.5` à `w-2.5 h-2.5`, trait affiné (`stroke-width 2 → 1.5`).
- **Bouton "Archiver" invisible** : `bg-amber-600` absent du CSS Tailwind compilé causait un texte blanc sur fond blanc. CSS reconstruit.

---

## [1.1.2] — 2026-06-07

### Ajouté
- **Archivage de véhicules** : un véhicule dont la LOA est terminée peut être archivé (owner uniquement) sans perdre l'historique. Il disparaît de la liste principale et apparaît dans une section repliée "Archivés (N)". Le désarchivage remet le véhicule dans la liste active.
  - `GET /api/vehicles/archived` — liste des véhicules archivés
  - `PATCH /api/vehicles/:id/archive` — archiver (owner)
  - `PATCH /api/vehicles/:id/unarchive` — désarchiver (owner)
  - Migration `009` : colonne `archived_at TIMESTAMPTZ NULL` sur `vehicles`
  - `GET /api/vehicles` filtre désormais `archived_at IS NULL`
  - Bouton Partager masqué sur un véhicule archivé
- **Suppression de contrats** : bouton poubelle sur chaque carte contrat LOA et assurance (visible owner uniquement). Modale de confirmation "Cette action est irréversible" avant suppression effective.
  - `DELETE /api/vehicles/:id/contracts/loa/:contract_id` (owner)
  - `DELETE /api/vehicles/:id/contracts/insurance/:contract_id` (owner)
- **Suppression de relevés km** : bouton poubelle discret sur chaque ligne de l'historique (visible owner et editor). Confirmation inline dans la ligne (boutons "Non" / "Oui, supprimer") sans bloquer l'écran.
  - `DELETE /api/vehicles/:id/mileage/:entry_id` (owner ou editor)

### Amélioré
- **Login** : le champ identifiant accepte désormais le nom d'utilisateur **ou** l'adresse email (recherche insensible à la casse sur `email`).

### Corrigé
- **Renouvellement de licence gratuite** : `POST /api/license/request` autorise désormais une nouvelle demande si le jeton précédemment envoyé a déjà été utilisé (activé). Nécessaire pour les utilisateurs ayant des LOA de 3-4 ans dont la licence annuelle arrive à expiration. L'anti-doublon reste actif tant que le jeton en cours n'a pas été consommé.

---

## [1.1.1] — 2026-06-06

### Ajouté
- **Réinitialisation du mot de passe** : flux complet "mot de passe oublié" par email.
  - `POST /api/user/forgot-password` (public) — cherche l'utilisateur par email, génère un token UUID, stocke son hash SHA-256 en base avec expiry 1h, envoie un email Resend contenant le lien de reset. Répond toujours `200` (ne révèle pas si l'email existe).
  - `POST /api/user/reset-password` (public) — vérifie le token (hash SHA-256 + expiry), valide la force du nouveau mot de passe (zxcvbn ≥ 3/4), met à jour le hash bcrypt, efface le token.
  - **Migration `008`** : colonnes `password_reset_token TEXT` et `password_reset_expires_at TIMESTAMPTZ` ajoutées à `users`.
  - **Frontend** : page `/forgot-password` (formulaire email, message générique) + page `/reset-password` (lit `?token=` depuis l'URL, formulaire double saisie, redirection `/login` après succès).
  - **Lien** "Mot de passe oublié ?" ajouté à côté du label "Mot de passe" sur la page de connexion.
  - Les deux routes sont exemptées du middleware 402 (licence).

---

## [1.1.0-appstore] — 2026-06-05

### Soumission App Store iOS

- **App soumise pour vérification** le 2026-06-05 (Apple ID : 6777175237, build 2)
- **Bundle ID** : `fr.tsodev.limtrack`
- **Prix** : €3.99 achat unique (lancement recommandé €1.99)
- **Catégorie** : Utilitaires / Finance

### Ajouté — Préparation technique
- **`ITSAppUsesNonExemptEncryption = false`** dans Info.plist — déclare l'usage de chiffrement standard exempté (HTTPS/TLS iOS), supprime l'obligation de documentation ANSSI pour la France
- **`ExportOptions.plist`** : méthode `app-store-connect`, signing automatique, team `9BF83RHWX9`
- **Icônes sans canal alpha** : toutes les tailles régénérées depuis `LimTrackx1024.png` via conversion JPEG intermédiaire (requis par App Store Connect)
- **`tauri.conf.json`** : `productName` LimTrack, `version` 1.1.0, `identifier` fr.tsodev.limtrack
- **`project.yml`** : bundle ID, PRODUCT_NAME et version synchronisés avec tauri.conf.json
- **Simulateurs créés** : iPhone 13 Pro Max (1284×2778, screenshots App Store) + iPad Pro 13" iOS 18.1 (screenshots iPad requis)
- **`docs/APPSTORE.md`** : fiche complète App Store Connect (mots-clés, descriptions, screenshots, prix, compte review)

### Corrigé
- **Build number** incrémenté à `2` après rejet Transporter (signing + alpha)

---

## [1.1.0] — 2026-06-05

### Ajouté — Préparation App Store iOS
- **Seed App Store review** : `sql/seed/seed_appstore_review.sql` — compte `apple.reviewer / AppReview2024!` avec 5 véhicules couvrant tous les cas d'usage iOS (LOA saine ✅, alerte km ⚠️, alerte date ⚠️, expiré+dépassé ❌, partagé 👁). Script `import_appstore_review.sh`.
- **Guide screenshots** : `docs/appstore-screenshots.md` — procédure complète Simulator, credentials, checklist tests, plan des 9 screenshots, tailles requises App Store (iPhone 15 Plus 6.7" obligatoire).

### Ajouté — Contrats LOA
- **Prix/km dépassement LOA** : champ optionnel `price_per_extra_km` (Float) sur les contrats LOA (migration `006`). Renseignable à la création ou via le bouton "€/km" sur chaque carte contrat. Accepte virgule et point comme séparateur décimal.
- **Estimation du coût de dépassement** : affiché en rouge/orange sur le widget dashboard, la liste détaillée et le rapport PDF — coût réel si dépassé, coût projeté si risque. Calcul : km_excess × prix/km.
- **Édition prix/km** : `PATCH /api/vehicles/:id/contracts/loa/:contract_id` — seul `price_per_extra_km` est modifiable (autres champs verrouillés — termes légaux).

### Ajouté — Rapport de flotte
- **GET /api/companies/:id/fleet-report** : endpoint dédié retournant véhicules + contrats actifs/dépassés en 3 requêtes SQL (`ANY($1)`) — 1 seul appel HTTP depuis le frontend.
- **PDF flotte enrichi** : chaque véhicule affiche ses contrats actifs avec km consommés, restants, projection, statut coloré (actif/risque/dépassé) et coût estimé si prix/km renseigné.
- **Types partagés** : `FleetReportVehicle` + `FleetReportContract` dans `common`.

### Ajouté — App Store iOS
- **Version Personal iOS** (`is_ios = true`) : flag en base, migration `007`. Masque la section Flotte dans la navbar et le profil. Sections Licence et Flotte dans le profil pilotées par `is_ios` (DB) et non par `is_tauri()` — fonctionne aussi depuis un navigateur web.
- **Conformité Apple (règle 3.1.1)** : sections "Licence gratuite" et "Soutenir le projet" (Ko-fi/GitHub Sponsors) masquées sur la page À propos pour les comptes iOS. Détection via `is_ios` du profil + cache localStorage (pas de flash au chargement).
- **Activation lifetime iOS** : `POST /api/ios/activate` — accordé au premier lancement, vérifié par `IOS_ACTIVATION_KEY` (Infisical), idempotent.
- **Page `/privacy`** : politique de confidentialité RGPD (obligatoire App Store).
- **Exception AGPL v3 App Store** : ajoutée dans `licence.md`.

### Corrigé — Safe area iOS
- **CSS variable `--nav-top`** : remplace `env(safe-area-inset-top)` inline dans tous les navbars. En contexte Tauri (classe `tauri-ios` posée par JS synchrone), utilise `max(env(safe-area-inset-top), 44px)` pour couvrir le Dynamic Island iPhone 15 Plus.
- **`overscroll-behavior-y: none`** sur le body — bloque le rubber-band iOS qui faisait remonter le contenu derrière l'encoche.
- **Bottom sheet** : boutons Ajouter/Rejoindre extraits du container scrollable (`hide_actions` prop sur `Vehicle_list`) et placés directement dans le flex column du panneau, suivis d'un spacer `env(safe-area-inset-bottom)`.
- **Panneau notifications** : position `top: calc(var(--nav-top) + 3.5rem)` — toujours sous la navbar quelle que soit la safe area. Bouton ✕ ajouté dans l'en-tête.
- **Champs username** : `autocapitalize="none"` + `autocorrect="off"` sur login et register — désactive la majuscule automatique iOS.

### Corrigé
- **CORS** : méthode `PATCH` ajoutée aux méthodes autorisées.

### Supprimé
- `frontend/src/pages/signup.rs` — page orpheline non référencée.

---

## [1.0.0] — 2026-06-05

> Première version stable. Application complète, open source AGPL v3, SaaS ready et Mobile ready (PWA).

### Ajouté
- **Export PDF contrat** : bouton PDF sur chaque carte LOA et Assurance — rapport stylé (statut, km consommés, restants, projection, dates) ouvert dans un nouvel onglet avec impression automatique.
- **Export CSV relevés kilométriques** : bouton CSV sur chaque carte contrat — 7 colonnes : Date, Kilométrage, Écart relevé précédent, Trajectoire idéale, Écart vs idéale, Statut trajectoire (En avance / En retard), Source.
- **Export PDF flotte** : rapport complet de l'entreprise (membres avec rôles, véhicules par organisation) généré côté frontend.
- **Export CSV flotte** : liste des véhicules de la flotte (marque, modèle, immatriculation, année, organisation).
- Tous les exports sont générés **100% côté frontend** (WASM) via Blob + URL.createObjectURL — aucun appel backend supplémentaire.

---

## [0.7.0] — 2026-06-04

### Dashboard administrateur
- **Page `/admin`** : accès réservé aux comptes `is_admin = true` (migration `005`, colonne `users.is_admin`).
- **Bouton Admin** dans la navbar principale — visible uniquement pour les admins, desktop (texte + icône) et mobile (icône seule).
- **Stats globales** : total utilisateurs, en essai, actifs, expirés, demandes de licence.
- **Génération de jeton** : formulaire admin (durée, type, email optionnel) — si l'email correspond à un compte existant, le jeton est assigné directement et la licence appliquée. Feedback visuel vert/orange. Rafraîchissement automatique après succès.
- **Liste utilisateurs** : tableau complet avec statut (trial/active/expired) et date d'expiration.
- **Demandes de licence** : historique des emails passés par `/request-license`.
- **Section Flottes** : entreprises dépliables avec membres (rôle fleet), organisations et véhicules.
- Routes `/api/admin/*` exemptées du middleware licence, protégées par l'extracteur `AdminUser`.

---

## [0.6.0] — 2026-06-04

### Infrastructure
- **Rebrand odo.io → LimTrack** : nouveau nom, nouveau domaine `limtrack.app`
- **Cloudflare Pages** : frontend déployé sur Cloudflare Pages via GitHub Actions, en remplacement de Netlify
- **`api.limtrack.app`** : backend Railway sur le nouveau domaine
- **Resend** : domaine d'envoi migré vers `limtrack.app`, domaine vérifié, DMARC configuré
- **GitHub** : dépôt renommé `TSODev/limtrack`, passé en **public**

### Modèle open source
- **Licence AGPL v3** : migration ELv2 → GNU Affero General Public License v3.0.
- **Licences gratuites sur demande** : `POST /api/license/request` — génère un jeton 365 jours et l'envoie par email. Anti-doublon 1 jeton/email (migration `004`).
- **Page `/request-license`** : formulaire email avec feedback et section dons.
- **Ko-fi** `ko-fi.com/limtrack` et **GitHub Sponsors** `github.com/sponsors/TSODev` intégrés dans `/about` et `/request-license`.

### Amélioré
- **Notice de complexité du mot de passe** : encadré informatif dans les formulaires d'inscription et de changement de mot de passe.
- **Suppression de la contrainte `minlength="8"` côté client** : validation exclusivement par `zxcvbn` côté backend.
- **`CONTACT_EMAIL` centralisé dans `config.rs`**.
- **URL de login via `API_BASE`** : suppression de l'URL hardcodée dans `login.rs`.

---

## [0.5.0] — 2026-06-01

### Ajouté
- **Gestion des secrets via Infisical** : `backend/src/secrets.rs` — fonction `load_secrets()` async appelée au démarrage de tous les binaires (`backend`, `gen-tokens`, `assign-license`, `notify-expiry`). Les secrets (`DATABASE_URL`, `JWT_SECRET`, `RESEND_API_KEY`) sont récupérés depuis [Infisical](https://infisical.com) via l'API REST (`/api/v3/secrets/raw`) et injectés comme variables d'environnement avant tout démarrage.
- **Fallback `.env`** : si `INFISICAL_TOKEN` est absent (développement local), `dotenvy` est utilisé automatiquement — aucun changement de workflow en local.

### Modifié
- **Railway** : `DATABASE_URL`, `JWT_SECRET` et `RESEND_API_KEY` supprimées des variables Railway. Remplacées par `INFISICAL_TOKEN`, `INFISICAL_PROJECT_ID`, `INFISICAL_ENVIRONMENT`, `INFISICAL_URL`.

### Infrastructure
- Instance Infisical EU cloud (`eu.infisical.com`), projet `odo-backend`, environnement `prod`.
- Authentification via Service Token (compatible E2EE Infisical cloud).

---

## [0.4.0] — 2026-06-01

### Ajouté
- **Jetons lifetime** : flag `--lifetime` dans `gen-tokens` — génère un jeton de 36 500 jours (~100 ans), exempt de toute alerte d'expiration.
- **Types de licence `personal` / `fleet`** : colonne `license_type` dans `license_tokens` (migration `002`), flag `--fleet` dans `gen-tokens`. Le panneau "Gestion de flotte" dans le Profil est masqué pour les licences `personal`.
- **Alertes d'expiration in-app** : la cloche de notifications affiche une alerte quand la licence approche de son terme. Seuils adaptatifs selon la durée du jeton : J-7 (30 jours), J-15 (3 mois), J-30 (1 an). Niveau danger à J-3. Jetons lifetime exemptés.
- **Notifications email d'expiration** via [Resend](https://resend.com) : tâche tokio intégrée au backend, déclenchée quotidiennement à 8h00 UTC. Template HTML professionnel avec CTA vers `/profile`. Anti-doublon 24h. Si `RESEND_API_KEY` est absente, les notifications sont silencieusement désactivées.
- **CLI `assign-license`** : assigne un jeton existant à un utilisateur par email (`--email` + `--token`) ou en lot depuis un fichier CSV (`--file batch.csv`, format `email,token`). Cumul de licences respecté. Trace `used_by`/`used_at` en base.
- **CLI `notify-expiry`** : wrapper pour déclencher manuellement l'envoi des notifications email.
- **Migrations** : `002_license_type.sql` (colonne `license_type`), `003_expiry_notif.sql` (colonne `expiry_notif_sent_at`).

### Modifié
- **`LicenseStatus`** (type partagé `common`) : ajout des champs `days_until_expiry` et `license_type`.
- **`GET /api/profile/license`** : retourne désormais `days_until_expiry` (seuil calculé depuis le dernier jeton) et `license_type`.
- **`notifier.rs`** : logique de notification extraite dans un module partagé entre le backend et le binaire `notify-expiry`.

---

## [0.3.1] — 2026-05-28

### Ajouté
- **Notice période d'essai à l'inscription** : encadré informatif "Période d'essai gratuite — 3 mois" affiché dans le formulaire d'inscription avant le bouton de soumission. Le message de succès rappelle également la durée d'essai.
- **Affichage d'erreur dans le panneau "Véhicules de la flotte"** : si le chargement échoue, un message d'erreur rouge est affiché à la place du contenu vide.

### Modifié
- **Middleware licence — mode lecture seule** : à l'expiration, les requêtes `GET` sont désormais autorisées (consultation possible). Seules les écritures (`POST`, `PUT`, `DELETE`, `PATCH`) retournent `402 Payment Required`.
- **Page fleet — layout** : alignement sur la page Profil (`max-w-4xl mx-auto` + `space-y-4 md:space-y-8`). Les panneaux ne prennent plus toute la largeur disponible sur grand écran.
- **Formulaire d'inscription — messages d'erreur** : le frontend lit désormais le corps JSON de la réponse pour afficher le vrai message d'erreur du backend (mot de passe trop faible, email déjà utilisé, etc.) au lieu d'un message générique.

### Corrigé
- **Rafraîchissement automatique du panneau "Véhicules de la flotte"** après affectation ou retrait d'un véhicule : `FleetVehiclesSection` est maintenant notifié via un signal `fleet_refresh` incrémenté par `VehiclesSection` après chaque opération.
- **HTTP 500 sur `GET /api/companies/:id/vehicles`** : SQLx marquait `org_name` (issu d'un `LEFT JOIN`) comme `NOT NULL` dans le cache offline. Un véhicule sans organisation causait un `ColumnDecode { UnexpectedNullError }` à runtime. Corrigé via la syntaxe `"org_name?"` dans les deux requêtes concernées (`list_fleet_vehicles` et `list_org_vehicles`). Cache `.sqlx/` régénéré.

---

## [0.3.0] — 2026-05-28

### Ajouté
- **Système de licences par jetons** : période d'essai gratuite de 3 mois à l'inscription, puis activation par jetons (`XXXX-XXXX-XXXX-XXXX`) d'une durée de 30, 90, 180 ou 365 jours. Les jetons sont cumulables (extension à partir de la date d'expiration courante).
- **Route `GET /api/profile/license`** : retourne le statut (`trial` / `active` / `expired`), la date de fin d'essai et la date d'expiration de licence.
- **Route `POST /api/profile/redeem`** : valide et active un jeton. Le token est vérifié par son hash SHA-256 ; un jeton déjà utilisé est rejeté avec `409 Conflict`.
- **Middleware de vérification d'accès** : toutes les routes `/api/*` retournent `402 Payment Required` si le compte est expiré (essai et licence épuisés). Exempté : `/login`, `/register`, `/api/profile/license`, `/api/profile/redeem`.
- **CLI `gen-tokens`** : génère des jetons en base et les affiche en clair une seule fois (`cargo run --bin gen-tokens -- --count N --days 30|90|180|365`).
- **Section Licence dans le Profil** : affichage du statut avec badge coloré, date d'expiration et formulaire de saisie de jeton.

---

## [0.2.1] — 2026-05-28

### Ajouté
- **Vérification de la solidité des mots de passe** via `zxcvbn` (score minimum 3/4) à l'inscription (`POST /api/user/register`) et au changement de mot de passe (`POST /api/profile/password`). Le feedback est retourné en clair si le mot de passe est refusé. Le username et l'email sont passés comme contexte pour détecter les mots de passe dérivés de l'identité.

### Modifié
- **Licence** : migration de MIT vers **Elastic License 2.0 (ELv2)**. Le code reste visible mais il est désormais interdit de fournir le logiciel en tant que service hébergé (SaaS) sans accord du titulaire.

### Corrigé
- **Suppression de compte** : erreur FK lors de la suppression d'un utilisateur membre ou administrateur d'une entreprise. Les tables `fleet_roles`, `company_members` et `companies` (via `created_by`) n'étaient pas nettoyées avant le `DELETE FROM users`. L'entreprise créée par l'utilisateur est désormais supprimée en premier (cascade sur orgs/membres/rôles), puis les rôles et memberships résiduels dans d'autres entreprises.
- **Suppression de compte — transfert de propriété d'entreprise** : si l'utilisateur est créateur d'une entreprise et qu'un autre administrateur global existe, `created_by` lui est transféré plutôt que de supprimer l'entreprise. Sans autre admin, l'entreprise est supprimée. Évite la perte de données pour les co-administrateurs.

---

## [0.2.0] — 2026-05-28

### Ajouté
- **Gestion de flotte d'entreprise** : création d'entreprises (nom, SIRET), organisations hiérarchiques, gestion des membres
- **Rôles fleet** : `admin`, `manager`, `viewer` — globaux ou par organisation, avec révocation
- **Vue flotte** : liste des véhicules par entreprise et par organisation (`GET /api/companies/:id/vehicles`)
- **Assignation de véhicules** à la flotte ou à une organisation (`POST/DELETE /api/vehicles/:id/fleet`)
- **Suppression de compte** : route `DELETE /api/profile` + zone dangereuse dans l'interface profil
- **Page fleet.rs** : interface complète de gestion de flotte côté frontend (Leptos)
- **PWA** : manifest + icône odo.io pour installation web
- **Tauri iOS** : support des safe areas (notch, Dynamic Island, home indicator), refactor `API_BASE` centralisé dans `config.rs`
- **Icône app** iOS toutes tailles

### Modifié
- **Tailwind CSS v4** : migration vers `@tailwindcss/cli` (remplacement de l'intégration npx)
- **Mobile UI** : bottom sheet, boutons icônes seuls sur mobile, notification bell en `fixed` sur mobile
- **VehicleCard, overlays** : remplacement des `<div>` par `<button>` pour la compatibilité iOS Safari
- **Widget kilométrage** : sparkline trajectoire idéale corrigée avec un seul relevé ; support contrat assurance

### Corrigé
- Impossible d'ajouter un véhicule quand la liste est vide
- Sparkline trajectoire idéale avec un seul relevé kilométrique
- Compatibilité iOS Safari : `<div>` → `<button>` sur VehicleCard et overlays
- Cache SQLx régénéré pour compilation Railway (`SQLX_OFFLINE=true`)
- Suppression des warnings : imports inutilisés, `format_km` dupliqué, `last_date`
- Double bouton sur la Home Page

---

## [0.1.0] — 2026-05-21

### Ajouté
- **Backend Axum 0.7** : structure initiale avec SQLx 0.8, tracing, PostgreSQL (NeonDB)
- **Authentification** : JWT (`jsonwebtoken`) + bcrypt — `POST /login`, `POST /api/user/register`
- **Gestion de véhicules** : CRUD complet — `GET/POST /api/vehicles`, `GET/DELETE/PATCH /api/vehicles/:id`
- **Rôles d'accès** : `owner`, `editor`, `viewer` avec restriction UI selon le rôle
- **Partage de véhicule** : codes à usage unique format `XXX-XXX-XXX` valables 24h (`POST /api/vehicles/:id/share`, `POST /api/vehicles/join`)
- **Révocation d'accès** : `DELETE /api/vehicles/:id/access/:user_id`, `DELETE /api/vehicles/:id/leave`
- **Contrats LOA** : km autorisés, date début/fin, calculs projection kilométrique, statuts `active` / `exceeded` / `closed`
- **Contrats Assurance** : limite annuelle, assureur, date estimée d'atteinte
- **Relevés kilométriques** : historique avec écart entre relevés, sparkline courbe réelle vs trajectoire idéale
- **Notifications** : cloche dans la navbar, alertes seuil km et proximité d'échéance, seuils personnalisables (sliders)
- **Page Profil** : modification du mot de passe (`POST /api/profile/password`), préférences notifications (`GET/PUT /api/profile/preferences`), gestion des partages
- **Frontend Leptos 0.6** (WASM) + Trunk
- **Interface responsive** : mobile-first, bottom sheet pour sélection de véhicule, boutons icônes seuls sur mobile
- **Page d'accueil** : image de fond, responsive
- **Workspace Cargo** : crate `common` avec types partagés backend/frontend
- **Déploiement production** : Railway (backend, Dockerfile, `SQLX_OFFLINE`), Netlify/Cloudflare Pages (frontend)

### Corrigé
- Suppression des fichiers sensibles et temporaires du suivi git
- Listener backend sur `0.0.0.0` pour Railway
- Cache SQLx offline pour compilation en CI

---

## [0.1.0-alpha] — 2026-05-10

### Ajouté
- Initialisation du dépôt
- Backend Axum minimal avec SQLx et tracing
- Route `POST /api/user/register`
- Auth JWT + gestion basique des véhicules
- Premier scaffold frontend Leptos
