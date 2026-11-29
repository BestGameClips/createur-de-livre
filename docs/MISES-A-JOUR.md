# Mises à jour signées
Avant de publier la première version, générer une clé avec `npm run tauri signer generate -- -w ~/.tauri/bookstudio.key`.
Conserver la clé privée hors du dépôt. Dans Settings > Secrets and variables > Actions, créer TAURI_SIGNING_PRIVATE_KEY et TAURI_SIGNING_PRIVATE_KEY_PASSWORD. Dans tauri.conf.json, ajouter plugins.updater.pubkey (contenu de la clé publique), endpoints ["https://github.com/BestGameClips/createur-de-livre/releases/latest/download/latest.json"] et bundle.createUpdaterArtifacts=true.
Ne jamais changer la clé entre versions sans stratégie de migration. La version installée avant cette configuration ne bénéficiera pas des mises à jour signées.
