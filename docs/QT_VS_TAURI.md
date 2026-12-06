# Qt 6 vs Tauri 2.x : évaluation pour RLE Archive

Date de rédaction : 2026-12-06. Portée : évaluation uniquement, aucun code ni prototype produit.
Auteur : agent A06 (expert Qt).

## 0. Méthode et limitations

- Les faits sourcés proviennent de pages officielles (Tauri, Qt, GitHub) consultées le jour de la rédaction. Ils sont référencés [S1] à [S12] en section 10.
- Aucune mesure (démarrage, mémoire, taille de binaire) n'a été exécutée dans cette évaluation : ni Qt ni un projet Tauri ne sont construits dans `D:\Claude\archiveur`. Toute valeur chiffrée non sourcée est marquée **ESTIMATION** et doit être remplacée par une mesure (voir section 9).
- Les fetchs ont été faits via un outil qui résume les pages : certaines formulations sont des paraphrases du résumé, pas des citations. À re-vérifier sur la page avant décision contractuelle (surtout la licence).
- Ce document n'est pas un avis juridique. L'analyse LGPL est à faire valider par l'expert licences (A15).
- Non vérifié faute de source consultée : état de l'intégration Rust/Qt (cxx-qt, qmetaobject-rs), support d'accessibilité réel de WebKitGTK/WKWebView/WebView2 dans une app Tauri, versions exactes de WebKitGTK livrées par Debian 12/13.

## 1. Contexte projet

RLE Archive : archiveur ZIP/7z/RAR, cibles Windows, macOS, Debian, interface « Apple-like », backend Rust prévu (Rust 1.100, Node 26, MSVC présents sur le poste de dev, cf. `docs/ENVIRONMENT_AUDIT.md`). Le travail lourd (compression, extraction, réparation) est dans le backend ; l'UI est surtout listes/arborescences, dialogues, barres de progression, drag and drop.

## 2. Résumé des deux options

| | Qt 6 | Tauri 2.x |
|---|---|---|
| Nature | Framework C++ complet (UI native-rendue, QML ou Widgets) | Shell Rust + webview du système ; UI en HTML/CSS/TS [S1] |
| Version de référence | Qt 6.12 (doc consultée) [S4] | tauri 2.13.0 / tauri-cli 2.13.0, publiés le 28 nov. (année non affichée par la page) [S10] |
| Langage UI | QML/JS ou C++ (Widgets) | TypeScript + framework web |
| Langage backend | C++ (Rust possible via liaison tierce, non vérifié) | Rust natif |
| Moteur de rendu | Propre à Qt (RHI/Widgets) | Webview OS : WebView2 / WKWebView / WebKitGTK [S1][S3][S8] |
| Licence du framework | LGPLv3 ou GPLv3 ou commerciale [S5][S6] | Apache-2.0 et MIT [S9] |

## 3. Performances

Faits sourcés :
- Tauri : le cœur est en Rust ; webview et backend communiquent par passage de messages (IPC) [S1]. Le travail CPU (compression) reste dans Rust, hors du processus de rendu, donc la comparaison porte surtout sur l'UI et sur le coût d'IPC.
- Qt : l'UI et la logique métier peuvent résider dans le même processus, sans sérialisation IPC si le backend est en C++.

Analyse (**ESTIMATION**, non mesurée) :
- Débit de compression/extraction : identique dans les deux cas si le moteur est le même (bibliothèques natives ou crates Rust). Le framework UI n'est pas le goulot.
- Démarrage à froid : Qt généralement rapide en natif ; Tauri dépend de l'initialisation de la webview (WebView2 est le cas le plus lent des trois, à mesurer).
- Listes très longues (archives de centaines de milliers d'entrées) : Qt (`QAbstractItemModel`, vue virtualisée native) est plus à l'aise ; côté web il faut une virtualisation de liste (faisable, à implémenter) et une pagination IPC pour ne pas transférer tout l'index d'un coup.
- Mise à jour de la progression : à limiter en fréquence dans les deux cas (ex. 10 à 30 Hz) ; l'IPC Tauri est suffisant pour cela (ESTIMATION).

## 4. Mémoire

Aucune donnée officielle chiffrée trouvée (la page Architecture de Tauri ne donne aucun chiffre [S1]).

- Tauri : processus Rust + processus(s) webview (le moteur du système, partagé avec l'OS selon plateforme). **ESTIMATION** : empreinte d'une app simple de l'ordre de plusieurs dizaines de Mo ; WebView2 lance plusieurs processus enfants.
- Qt : un seul processus ; **ESTIMATION** : empreinte plus basse pour une UI simple en Widgets, un peu plus haute avec QML/Quick et sa pile graphique.
- Verdict provisoire : léger avantage Qt (ESTIMATION) ; à confirmer par la mesure de la section 9.

## 5. Taille de distribution

Faits sourcés :
- Tauri n'embarque pas de moteur de rendu, il utilise la webview du système ; le binaire final est compilé depuis Rust sans runtime embarqué [S1]. La page « size » ne donne aucun chiffre minimal mais recommande un profil release (`lto`, `opt-level = "s"`, `panic = "abort"`, `strip`, `codegen-units = 1`) et l'option `removeUnusedCommands` (tauri >= 2.4) [S2].
- Windows : mode WebView2 `downloadBootstrapper` par défaut (+0 Mo), `embedBootstrapper` (+~1,8 Mo), `offlineInstaller` (+~127 Mo), runtime fixe (+~180 Mo). WebView2 est fourni avec Windows 10 (avril 2018+) et Windows 11 [S7].
- Qt : le déploiement exige les bibliothèques Qt, les plugins utilisés (dont accessibilité) et les modules QML [S11]. Le lien statique donne un exécutable autonome mais volumineux et sans plugins ; le lien partagé est plus souple mais multiplie les fichiers [S11].

**ESTIMATION** (non mesurée) : installateur Tauri de quelques Mo à ~10 Mo (hors runtime WebView2 hors-ligne) ; Qt Widgets dynamique de l'ordre de 20 à 40 Mo décompressé, Qt Quick plus. À mesurer.

## 6. Sécurité

Fait sourcé [S3] : le modèle Tauri sépare le code Rust (accès complet) du code webview (accès uniquement via l'IPC) ; les « capabilities » de la configuration limitent les commandes appelables par le frontend, avec scopes plus fins dans les commandes ; CSP et isolation pattern sont proposés. La page justifie l'usage de la webview système par des correctifs de sécurité fournis par l'OS plus vite que par des mises à jour d'app embarquant leur moteur [S3]. Signalement des vulnérabilités par GitHub advisories ou security@tauri.app ; la page indique qu'il n'y a pas de budget de bug bounty [S3]. La page ne mentionne pas d'audit.

Analyse :
- Pour un archiveur, le risque principal est dans le parsing d'archives hostiles (zip-slip, bombes de décompression, chemins absolus, liens symboliques), pas dans l'UI. Ce risque est identique dans les deux options et se traite dans le backend (voir A09).
- Tauri ajoute une surface web (XSS via noms de fichiers d'archive affichés dans le DOM). Mitigation : rendu texte seulement, CSP stricte, capabilities minimales. Qt n'a pas cette classe de risque (affichage de texte non interprété par défaut en Widgets/QML `Text.PlainText`, à régler explicitement).
- Rust côté backend (Tauri natif) apporte la sûreté mémoire ; en Qt/C++ le parsing resterait en C++ sauf si le backend Rust est conservé et relié par FFI (surface unsafe supplémentaire).
- Verdict : équivalent si les règles de validation de chemins sont appliquées dans le backend ; léger avantage Tauri pour la sûreté mémoire du cœur, léger avantage Qt pour l'absence de surface web.

## 7. Portabilité

Faits sourcés :
- Qt 6.12 : Windows 10 (1809+) et 11 x86_64 et ARM64 (Windows 10 : dernière version supportée par 6.12) ; macOS 14.4+ (x86_64, arm64) ; Debian 11.6 et 12 (x86_64, arm64) ; Ubuntu 22.04 et 24.04 ; binaires Linux liés à glibc 2.34 [S4].
- Tauri : Windows requiert WebView2 et les outils MSVC ; macOS Catalina 10.15 et plus ; Linux requiert le paquet `webkit2gtk-4.1` [S8]. Le MSI ne peut se construire que sous Windows ; le NSIS peut se cross-compiler depuis Linux/macOS mais c'est présenté comme dernier recours [S7].

Analyse :
- Tauri couvre des OS plus anciens que Qt (macOS 10.15 vs 14.4 pour Qt 6.12). Utile si des Mac anciens sont ciblés.
- Le point faible de Tauri est Linux/Debian : le rendu dépend de la version de WebKitGTK installée par la distribution (comportement et performances variables selon la release Debian, **à tester**). Qt embarque sa propre pile et se comporte de façon plus uniforme entre plateformes.
- Cohérence visuelle : Tauri hérite des différences entre trois moteurs web (CSS, polices, scrollbars) ; Qt rend de façon identique via sa propre pile.

## 8. Packaging, accessibilité, licences, maintenance

### 8.1 Packaging
- Tauri : formats listés Windows Installer et Microsoft Store ; macOS App Bundle et DMG ; Linux .deb, .rpm, AppImage (plus Snap, Flatpak, AUR) [S6bis : page Distribute, cf. S12]. Signature requise sur la plupart des plateformes ; macOS exige signature et notarisation hors App Store [S12]. Le MSI utilise WiX v3, le NSIS produit un `-setup.exe` [S7]. Le packaging est intégré au CLI.
- Qt : outils de déploiement par plateforme (pages dédiées) ; il faut livrer bibliothèques, plugins et modules QML [S11]. Le packaging final (MSI/NSIS/DMG/deb) reste à composer avec des outils tiers ou Qt Installer Framework (non vérifié ici). Effort de packaging plus élevé qu'avec Tauri (ESTIMATION).

### 8.2 Accessibilité
- Qt : utilise des API spécifiques à la plateforme pour exposer la structure de l'UI aux lecteurs d'écran et plages braille ; Widgets et Quick supportent le focus et la navigation clavier ; les Qt Quick Controls offrent des styles à fort contraste ; QML utilise les propriétés attachées `Accessible` (`name`, `description`, `role`) [S11b : pages Accessible, cf. S4bis]. Les pages consultées ne détaillent pas les backends (UIA, NSAccessibility, AT-SPI) : non vérifié.
- Tauri : l'accessibilité dépend du HTML sémantique et d'ARIA, interprétés par la webview du système. Un HTML correct est un bon vecteur d'accessibilité, mais le comportement réel avec VoiceOver, NVDA/Narrator et Orca sur WebKitGTK n'a pas été vérifié ici. À tester sur les trois OS.
- Verdict : pas de gagnant établi sans test ; Qt Widgets est le plus prévisible, un front web bien écrit est comparable (ESTIMATION).

### 8.3 Licences (point critique)
Faits sourcés :
- Qt : édition communautaire sous LGPL ou GPL ; l'édition commerciale existe ; on ne peut pas mélanger édition commerciale et communautaire dans un même projet, et passer de l'une à l'autre n'est en général pas permis sans accord de Qt [S5].
- Qt 6.12 : des modules sont GPLv3 seulement (pas LGPL) : Qt Canvas Painter, CoAP, Graphs, GRPC, HTTP Server, Lottie Animation, MQTT, Network Authorization, Qml Compiler, Quick 3D, Quick 3D Physics, Quick Timeline, Virtual Keyboard, Wayland Compositor [S6]. Les autres modules open source semblent LGPLv3 (déduction, la page ne les liste pas). Les outils sont GPLv3 avec exception Qt ; les exemples sont BSD-3 ou commerciaux [S6].
- Obligations LGPLv3 résumées [S5b : texte LGPL de la page Qt, cf. S4ter] : signaler l'usage de la bibliothèque et sa licence LGPL, fournir les copies de la GPL et de la LGPL, afficher la notice de copyright dans les notices affichées à l'exécution, permettre le re-lien (liaison dynamique ou fourniture de ce qui permet de re-lier), fournir les informations d'installation lorsque la GPL l'exige.
- Lien statique : Qt ne le présente pas comme interdit mais les échanges publics divergent ; la page Obligations de qt.io renvoie à la LGPL et indique que la licence commerciale est souvent le choix le plus sûr en cas de doute [S12b]. Les posts de forum cités (fourniture d'objets pour re-lier) sont des opinions, pas une source faisant autorité. **Recommandation : liaison dynamique uniquement.**
- Qt WebEngine : licence et taille non vérifiées (page consultée n'en parle pas).
- Tauri : Apache-2.0 et MIT [S9] ; aucune contrainte de copyleft sur l'application. Les dépendances (crates, npm) et les moteurs d'archives (RAR en particulier) restent à auditer séparément (A15) : la licence du framework UI ne règle pas la restriction RAR.

Analyse : si RLE Archive est open source compatible LGPL/GPL, Qt LGPL est viable avec liaison dynamique et notices. Si le produit doit rester fermé ou être vendu sans contraintes, il faut soit respecter strictement la LGPL (re-lien possible, notices, licence affichée, éviter les modules GPL-only), soit payer la licence commerciale. Tauri supprime ce sujet pour la couche UI.

### 8.4 Maintenance
- Tauri : version 2.13.0 observée dans les releases GitHub [S10], donc projet actif ; dépendance à l'écosystème Rust + Node (recompilations, mises à jour de crates, WRY/TAO). Les correctifs de la webview viennent de l'OS [S3], ce qui décharge l'équipe mais impose des tests de régression sur chaque version d'OS/webview.
- Qt : cycle de versions avec fin de support de plateformes (Windows 10 dernier supporté par 6.12 [S4]) ; mises à jour pour l'édition communautaire livrées avec délai et appliquées manuellement d'après la page de licence [S5]. Il faut suivre les versions de Qt, ce qui demande une compétence C++/QML.
- Compétences : l'équipe dispose d'agents Rust (A02), TypeScript (A04), Tauri (A05). Aucun agent dev Qt/QML permanent ; seul A06 évalue.

## 9. Mesures recommandées avant gel de décision (non réalisées)

1. Prototype minimal Tauri 2 et prototype minimal Qt 6 (Widgets ou Quick) affichant une liste virtualisée de 500 000 entrées, bouton ouvrir archive, barre de progression pilotée par le même backend Rust simulé.
2. Mesurer sur Windows 11, macOS (récent) et Debian 12 : taille de l'installateur, taille installée, temps de démarrage à froid/chaud, RSS après ouverture d'une archive de 100 000 entrées, FPS de défilement, CPU pendant la progression.
3. Tester VoiceOver, NVDA/Narrator et Orca sur chaque prototype (navigation liste, annonces de progression).
4. Faire valider le plan de conformité licences (A15) avant tout choix Qt.

## 10. Recommandation

**Retenir Tauri 2.x** pour RLE Archive, sous réserve des vérifications 2 et 3 ci-dessus sur Debian.

Arguments :
1. Le backend est en Rust : Tauri l'intègre nativement (commandes Rust directes), alors que Qt impose une couche de liaison C++/Rust dont la maturité n'a pas été vérifiée ici, ou un backend C++.
2. L'UI « Apple-like » est plus rapide à obtenir en CSS/TS avec des équipes TypeScript déjà prévues qu'avec des styles Qt Quick Controls personnalisés (ESTIMATION).
3. Licence : Apache-2.0/MIT [S9] contre LGPLv3 avec obligations de liaison dynamique et de notices, ou licence commerciale payante [S5][S6]. Réduit le risque juridique de la couche UI.
4. Packaging intégré (NSIS/MSI, DMG, deb/AppImage) [S7][S12] et installateur petit avec WebView2 en mode bootstrapper [S7].
5. Modèle de sécurité à capabilities explicites [S3] adapté à une app dont le backend manipule des fichiers non fiables.

Risques à surveiller et conditions de bascule vers Qt :
- Rendu et performance de WebKitGTK sur Debian (liste très longue, animations) : si les mesures sont insuffisantes, Qt devient plus pertinent pour Linux (ESTIMATION).
- Accessibilité via webview non vérifiée : si les tests lecteurs d'écran échouent sur une plateforme, reconsidérer Qt Widgets.
- Surface XSS : rendre les noms de fichiers en texte seul, CSP stricte, capabilities minimales.
- Si une exigence de mémoire minimale ou de démarrage quasi instantané ressort des mesures (section 9), Qt gagne.

Option de repli : garder le backend Rust derrière une API stable (crate de bibliothèque + CLI) pour que l'UI soit remplaçable (Tauri aujourd'hui, Qt demain) sans toucher aux moteurs d'archives.

## 11. Sources

Pages officielles consultées le 2026-12-06 :

- [S1] Tauri, Architecture : https://tauri.app/concept/architecture/
- [S2] Tauri, App Size : https://v2.tauri.app/concept/size/
- [S3] Tauri, Security : https://tauri.app/security/
- [S4] Qt 6.12, Supported Platforms : https://doc.qt.io/qt-6/supported-platforms.html
- [S5] Qt Licensing : https://www.qt.io/qt-licensing
- [S6] Qt 6, Licenses used in Qt : https://doc.qt.io/qt-6/licensing.html
- [S7] Tauri, Windows Installer : https://v2.tauri.app/distribute/windows-installer/
- [S8] Tauri, Prerequisites : https://v2.tauri.app/start/prerequisites/
- [S9] Tauri, licence (Apache-2.0 / MIT) : https://github.com/tauri-apps/tauri/blob/dev/LICENSE.spdx
- [S10] Tauri, Releases (2.13.0) : https://github.com/tauri-apps/tauri/releases
- [S11] Qt 6, Deploying Qt Applications : https://doc.qt.io/qt-6/deployment.html
- [S12] Tauri, Distribute : https://v2.tauri.app/distribute/

Références complémentaires citées dans le texte :
- Qt, Accessibility (général) : https://doc.qt.io/qt-6/accessible.html ; Qt Quick : https://doc.qt.io/qt-6/accessible-qtquick.html (Qt 6.12)
- Qt, LGPL (texte de licence) : https://doc.qt.io/qt-6/lgpl.html
- Qt, Obligations LGPL : https://qt.io/licensing/open-source-lgpl-obligations (extrait vu via recherche web) ; discussions de forum sur le lien statique : https://forum.qt.io/post/318058 (opinion, non autoritaire)

Les repères tels que « S6bis », « S11b », « S5b », « S12b » dans le texte renvoient à ces références complémentaires.
