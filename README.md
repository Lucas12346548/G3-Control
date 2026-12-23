![G3 Control](images/banniere.png)

# G3 Control

Un logiciel Windows libre et léger pour piloter la table de mixage MAONO G3, sans MAONO Arena.

G3 Control est un projet indépendant. Il n'est ni affilié ni approuvé par MAONO. MAONO est une marque de son propriétaire.

## Télécharger

[Télécharge l'installateur (fichier .exe) dans la dernière version](https://github.com/Lucas12346548/G3-Control/releases/latest)

1. Lance le fichier.
2. Le programme n'est pas signé. Si Windows affiche "Windows a protégé votre ordinateur", clique sur "Informations complémentaires" puis "Exécuter quand même".
3. L'installateur télécharge VB-CABLE s'il manque. Accepte la demande de Windows, puis redémarre le PC.

Windows 10 ou 11, 64 bits.

## Ce que fait le logiciel

1. Un volume par fader pour les applications ou le micro de ton choix.
2. Boutons Mute (applications et micros), voyants, réduction du bruit et retour casque.
3. Couleurs de la table et profils : un seul fichier à emporter sur une clé USB.
4. Soundboard à 4 pads : sons WAV, MP3, OGG ou FLAC, 8 couleurs, touche au choix ou aucune. Un deuxième appui arrête le son.
5. Envoi de la voix et des sons vers Discord par le câble virtuel VB-CABLE.
6. Démarrage avec Windows et icône près de l'horloge.

## Bon à savoir

1. Ferme MAONO Arena et les autres logiciels de mixage. Ils peuvent prendre la table ou le câble audio pour eux seuls.
2. Le logiciel est développé et essayé avec une seule table G3. Les couleurs des pads et l'arrêt par le bouton de la table ne sont pas encore confirmés sur la table.

## Compiler

Depuis Linux, avec Rust, la cible `x86_64-pc-windows-gnu` et MinGW :

    g3control/build.sh

L'installateur se compile avec [Inno Setup](https://jrsoftware.org/isinfo.php) 6.4 à partir de `g3control-installeur/MAONO_G3_Control.iss`.

## Crédits

1. Protocole USB : [KallePears/G3Mixer](https://github.com/KallePears/G3Mixer), complété par l'observation de MAONO Arena 3.3.2 pour l'interopérabilité.
2. [VB-CABLE](https://vb-cable.com) est un logiciel de VB-Audio, donationware. Il n'est pas inclus dans ce dépôt.
3. Police Ubuntu, licence dans `g3control/assets/UFL.txt`.

## Licence

[MIT](LICENSE) pour le code de ce dépôt. Les noms, logos et images de MAONO restent à leur propriétaire.
