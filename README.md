# BookStudio 0.1.0

Éditeur local de livres en Rust + Tauri 2 et JavaScript. Modèle autobiographie intégré, chapitres modifiables, texte enrichi, images, thèmes clair/sombre et export HTML. Impression A5 via la boîte d'impression du système.

## Développement
Installer Node.js 22, Rust stable et les prérequis Tauri pour votre système.
```sh
npm install
npm run tauri icon chemin/vers/logo.png
npm run tauri dev
npm run tauri build
```

## Windows
Dans Actions > BookStudio Windows > Run workflow, lancer la compilation. Le workflow prépare une release brouillon à vérifier avant publication. Aucune compilation réussie n'est encore confirmée.

## Mises à jour
Configurer impérativement les clés et le manifeste selon [la documentation](docs/MISES-A-JOUR.md) avant de distribuer une version destinée à recevoir des mises à jour signées.

## Projets
Choisir un fichier .bookstudio dans Enregistrer. Les sauvegardes suivantes sont automatiques après modification. Une copie .bookstudio.bak conserve la version précédente. Les images sont incorporées au fichier. Ne pas mettre les manuscrits dans le dépôt public.

## Limites
Première version non testée en environnement graphique. EPUB, couverture graphique, pagination interactive et export PDF natif restent à développer. Le PDF dépend de la fonction d'impression du système.
