![G3 Control](images/banniere.png)

# G3 Control

Un logiciel Windows libre et léger pour piloter la table de mixage MAONO G3, sans MAONO Arena.

G3 Control est un projet indépendant. Il n'est ni affilié ni approuvé par MAONO. MAONO est une marque de son propriétaire.

## Télécharger

[Télécharge l'installateur (fichier .exe) dans la dernière version](https://github.com/Lucas12346548/G3-Control/releases/latest)

1. Lance le fichier et suis l'installateur. Le logiciel s'installe sans droit administrateur.
2. Le programme n'est pas signé. Si Windows affiche "Windows a protégé votre ordinateur", vérifie que le fichier vient de cette page, clique sur "Informations complémentaires" puis "Exécuter quand même".
3. Si VB-CABLE manque, l'installateur le télécharge sur le site officiel. Accepte la demande de Windows, puis redémarre le PC.
4. Branche ta MAONO G3 et ferme MAONO Arena.

Windows 10 ou 11, 64 bits. Pour vérifier le fichier, compare le résultat de `Get-FileHash` avec l'empreinte `sha256` affichée à côté du fichier sur la page de la version.

![Accueil de G3 Control](images/accueil.png)

## Ce que fait le logiciel

1. Quatre pistes, une par fader. Sur chacune, tu choisis des applications, un micro ou le volume principal.
2. Bouton Mute sur la table ou à l'écran, avec le voyant rouge sur la table (réglable).
3. Le volume changé dans Windows met à jour l'écran et la table.
4. Réduction du bruit (deux niveaux) et retour casque.
5. Soundboard à 4 pads.
6. Envoi de ta voix et des sons vers Discord.
7. Réglage des lumières de la table.
8. Sauvegarde de tous les réglages dans un seul fichier.
9. Démarrage avec Windows et icône près de l'horloge.

## Soundboard

![Page Soundboard](images/soundboard.png)

1. Sons WAV, MP3, OGG ou FLAC.
2. Chaque pad a un nom, un volume et une couleur parmi les 8 de la table.
3. Lance un son avec le pad de la table, un clic, ou une touche de F1 à F12 quand la fenêtre est active. Tu peux aussi choisir "Aucune".
4. Un deuxième appui arrête le son.

## Dans Discord

1. Dans la page Soundboard, choisis ton micro dans "Mon micro" et ton casque dans "Mon casque (retour)".
2. Laisse "Vers Discord (câble virtuel)" sur le câble VB-CABLE.
3. Coche "Démarrer avec Windows" dans Paramètres. G3 Control met alors le câble en micro par défaut de Windows.
4. Dans Discord, laisse le micro sur "Par défaut" et coupe la suppression du bruit. Sans le démarrage avec Windows, choisis "CABLE Output" comme périphérique d'entrée.

Le réglage "Volume micro" monte jusqu'à 1000 %. Une voix poussée fort peut saturer.

## Lumières

![Page RGB](images/lumieres.png)

1. Anneau éteint, réactif au son, fixe ou en respiration.
2. Couleurs des mix live, perso et chat.
3. Couleurs du bouton muet et du bouton actif.
4. Touches en blanc et intensité.

## Sauvegarder sur une clé USB

1. Dans la page Profils, clique sur "Exporter" et choisis ta clé USB. Tu obtiens le fichier `MonG3.g3profil`.
2. Sur l'autre PC, installe G3 Control.
3. Dans la page Profils, clique sur "Importer" et choisis le fichier.

Le fichier contient les réglages, les lumières, le volume du micro, les applications de chaque piste et les sons. Si le micro ou le casque porte un autre nom sur l'autre PC, le logiciel le choisit à nouveau. "Démarrer avec Windows" et les pistes coupées sur le moment n'y sont pas.

## Bon à savoir

1. Ferme MAONO Arena et les autres logiciels de mixage. Ils peuvent prendre la table ou le câble audio pour eux seuls.
2. Discord reçoit ta voix par G3 Control. Laisse le logiciel tourner près de l'horloge. Quand tu le quittes, il rend à Windows ton vrai micro.
3. Le pad garde le chemin de ton fichier son. Ne déplace pas ce fichier après l'avoir choisi.
4. La molette gain de la table n'envoie rien au PC. Le logiciel ne peut pas l'afficher.
5. Le logiciel est développé et essayé avec une seule table G3. Les couleurs des pads et l'arrêt d'un son par le bouton de la table ne sont pas encore confirmés.

Les images de cette page viennent d'un ordinateur de test, sans table branchée, avec des réglages d'exemple.

## Ligne de commande

| Commande | Effet |
| --- | --- |
| `MAONO_G3_Control_Setup.exe /VERYSILENT` | installe ou met à jour sans fenêtre, sans installer VB-CABLE |
| `MAONO_G3_Control_Setup.exe /VERYSILENT /DIR="D:\G3Control"` | choisit le dossier |
| `MAONO_G3_Control_Setup.exe /VERYSILENT /LOG="C:\Temp\g3.log"` | écrit un journal d'installation |
| `unins000.exe /VERYSILENT` | désinstalle et garde les réglages (fichier dans le dossier du logiciel) |
| `g3control.exe --background` | lance le logiciel près de l'horloge, sans fenêtre |

Le nom du fichier téléchargé peut contenir un numéro. Adapte la commande.

## Tes fichiers

Ils sont dans `%APPDATA%\g3control`. Le bouton "Ouvrir le dossier du journal" de la page Paramètres ouvre ce dossier.

| Fichier ou dossier | Contenu |
| --- | --- |
| `profile.json` | tes réglages |
| `sons` | les sons d'un profil importé |
| `sauvegardes` | une copie des réglages faite avant une mise à jour |
| `journal_hid.txt` | les échanges avec la table, pour le diagnostic |
| `mesures.txt` | le CPU et la mémoire du logiciel, toutes les 10 secondes |

## Mises à jour

Depuis la version 2.3, quand une nouvelle version sort, un bouton "Installer" apparaît dans le logiciel et dans le menu près de l'horloge. Le logiciel télécharge l'installateur, vérifie sa signature et son SHA-256, l'installe puis se rouvre. Tes réglages sont gardés.

Il cherche 20 secondes après son lancement, puis une fois par jour, sur GitHub, dans un processus à part. Cette fonction est active seulement dans les versions publiées avec la clé de signature. Les changements sont dans [CHANGEMENTS.md](CHANGEMENTS.md).

## Compiler

Depuis Linux (Ubuntu), avec [Rust](https://rustup.rs) et MinGW :

    sudo apt install mingw-w64
    rustup target add x86_64-pc-windows-gnu
    sh g3control/build.sh

Le programme arrive dans `g3control/target/x86_64-pc-windows-gnu/release/g3control.exe`.

L'installateur se compile ensuite avec [Inno Setup](https://jrsoftware.org/isinfo.php) 6.4 à partir de `g3control-installeur/MAONO_G3_Control.iss`. Le résultat arrive dans `g3control-installeur/sortie`.

## Publier une version

1. Change le numéro dans `g3control/Cargo.toml`, `g3control/icon.rc` et `g3control-installeur/MAONO_G3_Control.iss`.
2. Note les changements dans `CHANGEMENTS.md`.
3. Envoie les changements sur la branche `main`. GitHub compile le logiciel et l'installateur, puis publie la version dans Releases avec les notes. Une version déjà publiée n'est pas remplacée.

Pour la mise à jour automatique, ajoute une seule fois le secret `UPDATE_SIGNING_KEY` dans Settings, Secrets and variables, Actions. Sa valeur est une clé privée ECDSA P-256 au format PEM. Sans elle, la version sort quand même, mais elle ne se met pas à jour toute seule.

## Dossiers du dépôt

| Dossier | Contenu |
| --- | --- |
| `g3control` | le logiciel, en Rust |
| `g3control-installeur` | l'installateur Inno Setup et ses images |
| `images` | la bannière, le logo et les captures |

## Crédits

1. Protocole USB : [KallePears/G3Mixer](https://github.com/KallePears/G3Mixer), complété par l'observation de MAONO Arena 3.3.2 pour l'interopérabilité.
2. [VB-CABLE](https://vb-cable.com) est un logiciel de VB-Audio, donationware. Il n'est pas inclus dans ce dépôt.
3. Police Ubuntu, licence dans `g3control/assets/UFL.txt`.

## Licence

[MIT](LICENSE) pour le code de ce dépôt. Les noms, logos et images de MAONO restent à leur propriétaire.
