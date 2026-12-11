# imgproc

Processeur d’images exécuté dans le navigateur. Les filtres sont écrits en
Rust, compilés en WebAssembly et appliqués localement, sans envoyer les images
à un serveur.

## Fonctionnalités

- Chargement d’image par sélection de fichier ou glisser-déposer.
- Filtres : niveaux de gris, inversion, Sobel, pixellisation et flou.
- Chaîne de filtres configurable : ajout, activation, réordonnancement et
  suppression.
- Réglages pour le seuil Sobel, la taille des blocs de la pixellisation et le rayon du flou.
- Comparaison avant/après et export PNG.
- Capture webcam avec mode miroir.
- Exécution des filtres dans un Web Worker, avec repli synchrone.
- Benchmark Sobel JavaScript / Rust-WASM.
- PWA installable et utilisable hors ligne après une première visite.
- Les images sont réduites si leur plus grand côté dépasse 2048 pixels.

## Prérequis

- Rust (édition 2024) et `rustup`.
- [`wasm-pack`](https://rustwasm.github.io/wasm-pack/installer/).
- Node.js et pnpm.
- Python 3 pour le serveur de développement.

Installer la cible WebAssembly et les dépendances JavaScript :

```sh
rustup target add wasm32-unknown-unknown
pnpm install
```

## Lancer en local

Compiler le crate WASM, puis démarrer le serveur :

```sh
pnpm build:wasm
pnpm dev
```

Ouvrir <http://localhost:8000>. Après toute modification du code Rust, relancer
`pnpm build:wasm`.

Le paquet généré est placé dans `www/pkg/` et n’est pas suivi par Git.

## Tests et qualité

```sh
cargo test
wasm-pack test --headless --firefox wasm
pnpm test:e2e
pnpm lint
```

Les tests navigateur Playwright utilisent Chromium. Si nécessaire, installer le
navigateur avec :

```sh
pnpm exec playwright install chromium
```

`pnpm test:e2e` démarre automatiquement le serveur de développement.

## PWA et webcam sur mobile

Les service workers, l’installation PWA et l’accès webcam exigent un contexte
sécurisé : HTTPS avec un certificat approuvé par le téléphone, ou `localhost`
pour les tests sur l’ordinateur. Une adresse HTTP locale comme
`http://192.168.x.x:8000` ne suffit pas.

La première visite doit se faire en ligne pour mettre les ressources en cache ;
les visites suivantes peuvent fonctionner hors ligne.

> **Test rapide sur le réseau local** : BrowserSync peut servir le site en HTTPS avec un certificat auto-signé :
>
> ```sh
> pnpm dlx browser-sync start --server www --port 8334 --https --no-open
> ```
>
> Ouvrez sur le téléphone l’adresse réseau indiquée par BrowserSync, par exemple `https://192.168.x.x:8334`. Le navigateur peut afficher un avertissement de sécurité. Ce certificat convient pour tester l’affichage, mais ignorer l’avertissement ne garantit pas que le navigateur considère la connexion comme sécurisée : l’installation PWA et l’accès à la webcam peuvent rester bloqués.
>
> Pour utiliser ces fonctions, configurez BrowserSync avec un certificat approuvé par le téléphone. Avec `mkcert`, le certificat doit couvrir l’adresse IP locale et l’autorité de certification doit être installée sur le téléphone.

## Déploiement sur GitHub Pages

Le workflow `.github/workflows/pages.yml` lance les vérifications sur les pull
requests, puis compile le module WebAssembly et déploie le contenu de `www/`
sur GitHub Pages à chaque push sur `main`. Il peut aussi être lancé
manuellement depuis l’onglet **Actions**.

Dans les paramètres du dépôt, sélectionnez **Settings → Pages → Build and
deployment → Source: GitHub Actions**. Une fois le workflow terminé, GitHub
affiche l’URL du site dans le déploiement `github-pages`.

## Structure

```text
.
├── Cargo.toml
├── core/                 # Algorithmes d’image Rust indépendants du navigateur
├── wasm/                 # Interface wasm-bindgen et tests navigateur
├── www/
│   ├── index.html
│   ├── js/               # Interface et logique JavaScript
│   ├── imgproc-worker.js
│   ├── manifest.webmanifest
│   ├── sw.js
│   └── pkg/              # Généré par pnpm build:wasm
└── tests/e2e/            # Tests Playwright
```
