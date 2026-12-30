<p align="center"><img src="images/banniere.png" alt="G3 Control, ta table de mixage, sous contrôle"></p>

# G3 Control

<p align="center"><b>Un logiciel Windows libre et léger pour piloter la table de mixage MAONO G3, sans MAONO Arena.</b></p>

<p align="center">
<a href="https://github.com/Lucas12346548/G3-Control/releases/latest"><img src="https://img.shields.io/github/v/release/Lucas12346548/G3-Control?label=version&color=0a84ff" alt="Dernière version"></a>
<a href="https://github.com/Lucas12346548/G3-Control/releases"><img src="https://img.shields.io/github/downloads/Lucas12346548/G3-Control/total?label=t%C3%A9l%C3%A9chargements&color=0a84ff" alt="Nombre de téléchargements"></a>
<img src="https://img.shields.io/badge/Windows-10%20et%2011%2C%2064%20bits-0a84ff" alt="Windows 10 et 11, 64 bits">
<a href="LICENSE"><img src="https://img.shields.io/badge/licence-MIT-0a84ff" alt="Licence MIT"></a>
</p>

<p align="center"><a href="https://github.com/Lucas12346548/G3-Control/releases/latest/download/MAONO_G3_Control_Setup.exe"><img src="https://img.shields.io/badge/T%C3%A9l%C3%A9charger%20pour%20Windows-0a84ff?style=for-the-badge" height="46" alt="Télécharger pour Windows"></a></p>

<p align="center"><a href="#installation-en-images">Installer</a> · <a href="#premiers-pas">Premiers pas</a> · <a href="#les-pages-du-logiciel">Les pages</a> · <a href="#dans-discord">Discord</a> · <a href="#questions-fréquentes">Questions</a></p>

<p align="center"><img src="images/demo.gif" width="832" alt="G3 Control en action : faders, bouton Mute, soundboard et pages du logiciel"></p>

G3 Control est un projet indépendant. Il n'est ni affilié ni approuvé par MAONO. MAONO est une marque de son propriétaire.

## Ce que fait le logiciel

| 🎚️ Quatre pistes | 🔇 Mute | 🎵 Soundboard |
| --- | --- | --- |
| Une piste par fader. Tu choisis des applications, un micro ou le volume principal. | Bouton sur la table ou à l'écran, avec le voyant rouge sur la table (réglable). | 4 pads avec ton son, un nom, un volume et une couleur. |
| **🎙️ Micro** | **💡 Lumières** | **💾 Sauvegarde** |
| Réduction du bruit par réseau de neurones (Léger ou Fort), retour casque, et ta voix envoyée vers Discord avec les sons. | Anneau, pads, mix, boutons muet et actif, touches, luminosité, avec la table en 3D. | Un seul fichier à copier sur une clé USB pour retrouver tes réglages sur un autre PC. |

Le volume changé dans Windows met à jour l'écran et la table. Le logiciel peut démarrer avec Windows et rester près de l'horloge.

## Menu près de l'horloge et thèmes

Un clic droit sur l'icône ouvre le menu : les quatre sons, le mute des pistes, le soundboard et le mode jeu, sans ouvrir la fenêtre.

Tu choisis parmi 23 thèmes, avec des boutons et des en-têtes en dégradé. Les animations sont courtes et légères : un anneau part du bouton cliqué, de la piste coupée ou du pad qui démarre, et un trait file sous l'en-tête au changement de page. Elles ne redessinent que ces petites zones.

À la première installation, une présentation te fait choisir ton thème et te montre les fonctions. Tu peux la passer, et la revoir depuis Réglages.

<p align="center"><img src="images/bienvenue.png" width="560" alt="Présentation avec le choix du thème"></p>

Le mode jeu ferme la fenêtre quand un jeu passe en plein écran sur le même écran. Sans fenêtre, le logiciel utilise moins de 1 Mo de mémoire (mesuré sur Windows Server 2025, sans table).

## Installation en images

[Télécharge MAONO_G3_Control_Setup.exe](https://github.com/Lucas12346548/G3-Control/releases/latest/download/MAONO_G3_Control_Setup.exe), puis lance le.

**1. Clique sur Suivant.**

<p align="center"><img src="images/installation-1.png" width="700" alt="Accueil de l'installateur"></p>

**2. Garde le dossier proposé, puis clique sur Installer.** Aucun droit administrateur n'est demandé pour le logiciel.

<p align="center"><img src="images/installation-2.png" width="700" alt="Choix du dossier d'installation"></p>

**3. Clique sur Lancer G3 Control.**

<p align="center"><img src="images/installation-3.png" width="700" alt="Installation terminée"></p>

À savoir pendant l'installation :

1. Le programme n'est pas signé. Si Windows affiche "Windows a protégé votre ordinateur", vérifie que le fichier vient de cette page, clique sur "Informations complémentaires" puis "Exécuter quand même".
2. Si VB-CABLE manque, l'installateur le télécharge sur le site officiel. Accepte la demande de Windows, puis redémarre le PC.
3. Pour vérifier le fichier, compare le résultat de `Get-FileHash` avec l'empreinte `sha256` affichée à côté du fichier sur la page de la version.

## Premiers pas

1. Branche ta MAONO G3 en USB et ferme MAONO Arena.
2. Ouvre G3 Control. En haut à droite, le texte passe de "G3 absente" à "G3 connectée".
3. Clique sur le haut d'une piste et coche ce que le fader doit régler.
4. Ouvre la page Soundboard et clique sur un pad puis sur "Choisir un fichier".

<p align="center"><img src="images/pistes.png" width="780" alt="Choix des applications et des micros d'une piste"></p>

## Les pages du logiciel

### Mixage

Les quatre faders, les boutons Mute, la réduction du bruit, le monitoring et les quatre pads.

Le bouton Bruit nettoie la voix que G3 envoie dans le câble virtuel. « Léger » (RNNoise) coûte très peu. « Fort » (DeepFilterNet 3) enlève beaucoup plus de bruit et demande un PC plus récent. Choisis « CABLE Output » comme micro dans Discord ou dans ton jeu. Le bouton de la table règle aussi le filtre matériel de la G3.

Le bouton lien, à côté de Mute, envoie le son de la piste dans ton micro : tes amis entendent ta musique ou ta vidéo sur Discord. Il faut le câble virtuel. Coupe la suppression du bruit dans Discord, sinon il efface la musique. Sur « Volume principal », Discord n'est pas renvoyé.

<p align="center"><img src="images/accueil.png" width="780" alt="Page Mixage"></p>

### Soundboard

1. Sons WAV, MP3, OGG ou FLAC.
2. Chaque pad a un nom, un volume et une couleur parmi les 8 de la table.
3. Lance un son avec le pad de la table, un clic, ou une touche de F1 à F12 quand la fenêtre est active. Tu peux aussi choisir "Aucune".
4. Un deuxième appui arrête le son.

<p align="center"><img src="images/soundboard.png" width="780" alt="Page Soundboard"></p>

### RGB

La table en 3D montre le résultat. Tu peux cliquer sur une zone de la table pour la régler.


1. Anneau éteint, réactif au son, fixe ou en respiration.
2. Couleurs des mix live, perso et chat.
3. Couleurs des quatre pads.
4. Couleurs des boutons Mute, piste active et piste coupée.
5. Touches blanches ou sombres, et luminosité.

<p align="center"><img src="images/lumieres.png" width="780" alt="Page RGB avec la table en 3D"></p>

### Profils

Pour passer tes réglages sur un autre PC :

1. Clique sur "Exporter" et choisis ta clé USB. Tu obtiens le fichier `MonG3.g3profil`.
2. Sur l'autre PC, installe G3 Control.
3. Clique sur "Importer" et choisis le fichier.

<p align="center"><img src="images/profils.png" width="780" alt="Page Profils"></p>

Le fichier contient les réglages, les lumières, le volume du micro, les applications de chaque piste et les sons. Si le micro ou le casque porte un autre nom sur l'autre PC, le logiciel le choisit à nouveau. "Démarrer avec Windows" et les pistes coupées sur le moment n'y sont pas.

### Réglages

Cinq catégories : Démarrage, Apparence, Table G3, Mise à jour et Utilisation du PC.

<p align="center"><img src="images/parametres.png" width="780" alt="Page Réglages"></p>

## Dans Discord

1. Dans la page Soundboard, choisis ton micro dans "Mon micro" et ton casque dans "Mon casque (retour)".
2. Laisse "Vers Discord (câble virtuel)" sur le câble VB-CABLE.
3. Active "Démarrer avec Windows" dans Réglages. G3 Control met alors le câble en micro par défaut de Windows.
4. Dans Discord, laisse le micro sur "Par défaut" et coupe la suppression du bruit. Sans le démarrage avec Windows, choisis "CABLE Output" comme périphérique d'entrée.

Le réglage "Volume de ma voix" monte jusqu'à 1000 %. G3 retient lui même les pics de ta voix. La barre sous le réglage montre ce que Discord reçoit. Dans Discord, coupe le contrôle automatique du gain, sinon il annule ton réglage.

## Questions fréquentes

<details>
<summary><b>Le logiciel reste sur "G3 absente"</b></summary>

Vérifie que la table est branchée en USB. Ferme MAONO Arena et les autres logiciels de mixage. Ils peuvent garder la table pour eux seuls.

</details>

<details>
<summary><b>Mon application n'est pas dans la liste d'une piste</b></summary>

Elle apparaît quand elle a ouvert un son. Lance la, joue un son, puis rouvre la liste.

</details>

<details>
<summary><b>Mes amis n'entendent pas mes sons sur Discord</b></summary>

Dans la page Soundboard, vérifie que "Vers Discord" est sur le câble VB-CABLE et que "Couper les sons" est désactivé. Dans Discord, choisis "CABLE Output" comme périphérique d'entrée, ou suis la section Dans Discord plus haut. G3 Control doit rester ouvert.

</details>

<details>
<summary><b>Ma voix est trop faible</b></summary>

Monte "Volume de ma voix" dans la page Soundboard. Il va jusqu'à 1000 %. G3 retient lui même les pics de ta voix. La barre sous le réglage montre ce que Discord reçoit. Dans Discord, coupe le contrôle automatique du gain, sinon il annule ton réglage.

</details>

<details>
<summary><b>La molette gain ne bouge pas à l'écran</b></summary>

La molette gain de la table n'envoie rien au PC. Le logiciel ne peut pas l'afficher.

</details>

<details>
<summary><b>Ça marche avec une autre table ?</b></summary>

Non. Le logiciel est fait pour la MAONO G3.

</details>

<details>
<summary><b>Comment je désinstalle ?</b></summary>

Dans les paramètres de Windows, page Applications, désinstalle G3 Control. Windows te demande si tu veux aussi supprimer tes réglages. Réponds Non pour les garder.

</details>

## Bon à savoir

1. Discord reçoit ta voix par G3 Control. Laisse le logiciel tourner près de l'horloge. Quand tu le quittes, il rend à Windows ton vrai micro.
2. Le pad garde le chemin de ton fichier son. Ne déplace pas ce fichier après l'avoir choisi.
3. Le logiciel est développé et essayé avec une seule table G3. Les couleurs des pads et l'arrêt d'un son par le bouton de la table ne sont pas encore confirmés.

Les images de cette page viennent d'un ordinateur de test, sans table branchée, avec des réglages d'exemple.

## Mises à jour

Depuis la version 2.3, quand une nouvelle version sort, un bouton "Installer" apparaît dans le logiciel et dans le menu près de l'horloge. Le logiciel télécharge l'installateur, vérifie sa signature et son SHA-256, l'installe puis se rouvre. Tes réglages sont gardés.

Il cherche 20 secondes après son lancement, puis une fois par jour, sur GitHub, dans un processus à part. Cette fonction est active seulement dans les versions publiées avec la clé de signature. Après une mise à jour, une fenêtre montre une seule fois ce qui a changé. Réglages, puis Mise à jour, garde l'historique, lisible sans Internet. Les notes viennent de [CHANGEMENTS.md](CHANGEMENTS.md).

## Pour aller plus loin

<details>
<summary><b>Ligne de commande</b></summary>

| Commande | Effet |
| --- | --- |
| `MAONO_G3_Control_Setup.exe /VERYSILENT` | installe ou met à jour sans fenêtre, sans installer VB-CABLE |
| `MAONO_G3_Control_Setup.exe /VERYSILENT /DIR="D:\G3Control"` | choisit le dossier |
| `MAONO_G3_Control_Setup.exe /VERYSILENT /LOG="C:\Temp\g3.log"` | écrit un journal d'installation |
| `unins000.exe /VERYSILENT` | désinstalle et garde les réglages (fichier dans le dossier du logiciel) |
| `g3control.exe --background` | lance le logiciel près de l'horloge, sans fenêtre |

Le nom du fichier téléchargé peut contenir un numéro. Adapte la commande.

</details>

<details>
<summary><b>Tes fichiers</b></summary>

Ils sont dans `%APPDATA%\g3control`. Le bouton "Ouvrir le dossier" (Réglages, Utilisation du PC) ouvre ce dossier.

| Fichier ou dossier | Contenu |
| --- | --- |
| `profile.json` | tes réglages |
| `sons` | les sons d'un profil importé |
| `sauvegardes` | une copie des réglages faite avant une mise à jour |
| `journal_hid.txt` | les échanges avec la table, pour le diagnostic |
| `mesures.txt` | le CPU et la mémoire du logiciel, toutes les 10 secondes |

</details>

<details>
<summary><b>Compiler</b></summary>

Depuis Linux (Ubuntu), avec [Rust](https://rustup.rs) et MinGW :

    sudo apt install mingw-w64
    rustup target add x86_64-pc-windows-gnu
    sh g3control/build.sh

Le programme arrive dans `g3control/target/x86_64-pc-windows-gnu/release/g3control.exe`.

L'installateur se compile ensuite avec [Inno Setup](https://jrsoftware.org/isinfo.php) 6.4 à partir de `g3control-installeur/MAONO_G3_Control.iss`. Le résultat arrive dans `g3control-installeur/sortie`.

</details>

<details>
<summary><b>Publier une version</b></summary>

1. Change le numéro dans `g3control/Cargo.toml`, `g3control/icon.rc` et `g3control-installeur/MAONO_G3_Control.iss`.
2. Note les changements dans `CHANGEMENTS.md`.
3. Envoie les changements sur la branche `main`. GitHub compile le logiciel et l'installateur, puis publie la version dans Releases avec les notes. Une version déjà publiée n'est pas remplacée.

Pour la mise à jour automatique, ajoute une seule fois le secret `UPDATE_SIGNING_KEY` dans Settings, Secrets and variables, Actions. Sa valeur est une clé privée ECDSA P-256 au format PEM. Sans elle, la version sort quand même, mais elle ne se met pas à jour toute seule.

</details>

<details>
<summary><b>Dossiers du dépôt</b></summary>

| Dossier | Contenu |
| --- | --- |
| `g3control` | le logiciel, en Rust |
| `g3control-installeur` | l'installateur Inno Setup et ses images |
| `images` | la bannière, le logo et les captures |

</details>

## Crédits

1. Protocole USB : [KallePears/G3Mixer](https://github.com/KallePears/G3Mixer), complété par l'observation de MAONO Arena 3.3.2 pour l'interopérabilité.
2. [VB-CABLE](https://vb-cable.com) est un logiciel de VB-Audio, donationware. Il n'est pas inclus dans ce dépôt.
3. Police Ubuntu, licence dans `g3control/assets/UFL.txt`.
4. Réduction du bruit : RNNoise, DeepFilterNet et tract, licences dans [LICENCES-TIERS.md](LICENCES-TIERS.md).

## Licence

[MIT](LICENSE) pour le code de ce dépôt. Les noms, logos et images de MAONO restent à leur propriétaire.
