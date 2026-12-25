# Changements

## Version 3.5
1. Toutes les animations façon Apple sont retirées (ressorts, pages et blocs qui glissent, anneaux, égaliseur des pads).
2. Nouvelles animations, courtes et légères : la pastille des onglets, les interrupteurs et le survol. Seul le petit élément touché bouge.
3. Un changement de page redessine la fenêtre une seule fois, contre une dizaine de fois avant.
4. Le thème et la photo de la table changent d'un coup, sans fondu. La présentation de départ ne se redessine plus en continu.
5. La table, les faders, les commandes USB et tes réglages enregistrés ne changent pas.

## Version 3.4
1. Processeur : le dessin de la fenêtre prend environ deux fois moins de temps pendant les changements de page et les animations (mesuré : 12,9 ms puis 6,4 ms par image).
2. Le fond de la fenêtre est calculé une seule fois, puis recopié. La fenêtre ouverte prend environ 3 Mo de plus, rendus à la fermeture.
3. Au changement de page, les blocs glissent et seul le texte apparaît en fondu.
4. La table, les faders, les commandes USB et tes réglages enregistrés ne changent pas.

## Version 3.3
1. Processeur : un niveau sonore qui bouge ne redessine plus que la page qui le montre, 15 fois par seconde au plus, et 2 fois par seconde quand la fenêtre n'est pas active. Avant, toute page était redessinée en continu dès qu'il y avait du son.
2. Mémoire : elle est aussi rendue à Windows quand la fenêtre reste ouverte sans qu'on s'en serve (inactive, ou 8 secondes sans souris ni clavier).
3. Animations : plus de page vide pendant une image au changement de page, tous les blocs arrivent ensemble, plus de rebond ni de texte qui tremble au survol.
4. Les noms des onglets et des réglages restent lisibles pendant que la pastille glisse.
5. La table, les faders, les commandes USB et tes réglages enregistrés ne changent pas.

## Version 3.2
1. Page Soundboard refaite : trois cartes avec leur titre, des pads plus grands en couleur, des curseurs et des listes plus lisibles.
2. Animations à ressort, comme sur iPhone : elles partent vite, se posent en douceur et suivent ta souris sans à-coup. Les vagues et les reflets sont retirés.
3. Menu près de l'horloge : plus simple et sans les effets qui buguaient. La partie Lumières est retirée du menu, elle reste dans la page RGB.
4. Le volume de ta voix est le même partout : la piste de ton micro affiche le même nombre que la page Soundboard.
5. Les noms de sons trop longs tiennent sur une ligne.
6. La table, les faders, les commandes USB et tes réglages enregistrés ne changent pas.

## Version 3.1
1. 17 nouveaux thèmes, 23 au total : Néon, Cyberpunk, Coucher de soleil, Lave, Océan, Aurore, Émeraude, Or, Galaxie, Matrix, Glace, Framboise, Vampire, Carbone, Lavande, Pêche et Ciel.
2. Chaque thème a son en-tête en dégradé, ses boutons en dégradé et un fond avec des touches de lumière.
3. Changement de page : les blocs arrivent l'un après l'autre, du côté de la page choisie.
4. Au clic, une vague part du bouton. Au survol, les boutons se soulèvent avec un halo et un reflet.
5. Mute envoie un anneau rouge. Un pad qui joue brille et montre un petit égaliseur. Le thème change en fondu.
6. Les animations restent coupées si Windows les désactive, ou avec « Réduire les animations ».
7. La table, les faders, les commandes USB et tes réglages enregistrés ne changent pas.

## Version 3.0
1. Interface entièrement nouvelle, aux couleurs du logo. La page Mixage montre les 4 pistes, leur volume, leur Mute, les 4 pads, Bruit et Retour casque.
2. Page RGB : la table en 3D (vue 3D ou vue du dessus) change avec tes réglages. Onglets Anneau, Pads, Mute, Mix et Touches.
3. Réglages rangés en 5 catégories : Démarrage, Apparence, Table G3, Mise à jour et Utilisation du PC.
4. Nouveau thème G3 aux couleurs du logo, choisi par défaut. Le thème Minuit est remplacé par Sombre.
5. Animations courtes. Elles sont coupées si Windows les désactive.
6. Plus aucun redessin quand rien ne bouge. Mesuré sur Windows Server 2025 sans table : fenêtre ouverte, 5,6 à 10,4 Mo et 0,24 % d'un coeur au plus. Fenêtre fermée, 0,7 Mo et 0 %. La fenêtre ouverte prend plus de mémoire que la version 2.7 (2,1 Mo sur la première page).
7. La table, les faders, les commandes USB et tes réglages enregistrés ne changent pas.

## Version 2.7
1. Volume du micro : G3 retient lui même les pics de ta voix et met le câble virtuel à 100 %. Au test, une voix faible sort environ 8 fois plus fort à 970 % qu'à 100 %.
2. Nouvelle barre sous le volume du micro : le niveau que Discord reçoit. G3 prévient si Discord écoute ton micro au lieu du câble.
3. Fenêtre fermée et voix activée : environ 40 % de processeur en moins et 0,7 Mo de mémoire en moyenne (mesuré sur Windows Server 2025 sans table).
4. La table, les faders et les commandes USB ne changent pas.

## Version 2.6
1. Nouveau menu près de l'horloge (clic droit) : les quatre sons, le mute des pistes, les lumières de la table, le mode jeu et la mise à jour.
2. Présentation à la première installation, avec le choix du thème et un bouton "Passer". Elle se relance depuis Paramètres.
3. Six thèmes : Sombre, Minuit, Violet, Clair, Sakura, Menthe.
4. Mode jeu : un jeu en plein écran sur le même écran ferme la fenêtre de G3.
5. Mémoire mesurée sur Windows Server 2025 sans table : moins de 1 Mo sans fenêtre.
6. La table, les faders et les commandes USB ne changent pas.

## Version 2.5
1. Nouveau bouton lien sur chaque piste : il envoie le son de la piste dans ton micro, par le câble virtuel. Il suit le volume de la piste et se coupe avec Mute. Testé sur Windows Server 2025.
2. La table, les faders et les commandes USB ne changent pas.

## Version 2.4
1. Les pages Soundboard et Paramètres sont refaites. "Couper le soundboard" s'appelle maintenant "Couper les sons".
2. Mémoire : fenêtre fermée, le logiciel rend sa mémoire à Windows.
3. La table, les faders et les commandes USB ne changent pas.

## Version 2.3
1. Mise à jour automatique activée : cette version est signée. Installe la à la main une fois, les suivantes seront proposées dans le logiciel.

## Version 2.2
1. Mise à jour automatique : quand une nouvelle version sort, un bouton "Installer" apparaît. Le logiciel télécharge, vérifie la signature, installe puis se rouvre. Rien ne s'ouvre tout seul pendant que tu joues. Active si la version a été publiée avec la clé de signature.
2. La table, les faders et les commandes USB ne changent pas.

## Version 2.1
1. Mémoire : fenêtre fermée, la liste des applications n'est relue que quand Windows signale un nouveau son, ou une fois par minute.
2. Profils : "Exporter" crée un seul fichier MonG3.g3profil (réglages, lumières, volume du micro, sons), à copier sur une clé USB. "Importer" le reprend sur un autre PC et rechoisit un micro ou un casque qui porte un autre nom. Les anciens dossiers g3-profil s'importent encore en choisissant leur fichier profile.json.
3. Un son effacé du PC n'empêche plus d'exporter le reste.
4. Les commandes USB ne changent pas.

## Version 2.0
1. Le réglage "Volume micro" de la page Soundboard monte jusqu'à 1000 % (150 % avant). Il agit sur la voix envoyée à Discord par le câble virtuel. Une voix poussée fort peut saturer.
2. Les commandes USB ne changent pas.

## Version 1.99
1. Micro au choix sur une piste. Le choix d'une piste a une partie "Micros". Le fader règle le volume du micro, le bouton Mute le coupe, à l'écran et sur la table.
   Un micro retiré d'une piste coupée retrouve son son.
2. Mémoire : les objets audio de Windows sont gardés au lieu d'être recréés toutes les 2 secondes (la liste des applications est renouvelée toutes les 10 secondes). La liste complète des périphériques n'est relue que quand un appareil est branché ou débranché.
3. Mémoire : défiler une page ou changer la taille de la fenêtre n'ajoute plus d'états à chaque fois.
4. Un son en cours n'est plus coupé quand le logiciel réessaie d'ouvrir le micro.
5. Après avoir débranché la table ou le micro, le son se rouvre tout seul.
6. La coche "Démarrer avec Windows" du menu près de l'horloge suit le réglage de la fenêtre.
7. Le journal des mesures de RAM repart quand il est plein au lieu de s'arrêter.
8. Le profil ne peut plus être à moitié écrit si le PC s'éteint.
9. "Retirer" arrête aussi le son du pad. L'import d'un profil garde le réglage du micro Windows de ce PC.
10. Les commandes USB ne changent pas.

## Version 1.98
1. Le menu des touches de chaque pad propose "Aucune". Le pad reste utilisable à l'écran et sur la table.
2. Les commandes USB ne changent pas.

## Version 1.97
1. Un deuxième appui sur un pad pendant la lecture arrête son son. Les autres pads continuent.
   Vaut pour le pad de la table, le clic à l'écran et la touche du clavier.
2. Les commandes USB ne changent pas.
Appui sur la table NON testé.

## Version 1.96
1. La couleur d'un pad du soundboard s'affiche sur la table. Commande relevée dans MAONO Arena 3.3.2.
2. Le choix de couleur propose les 8 couleurs de la G3 (les anciennes couleurs prennent la plus proche).
3. Les autres commandes USB ne changent pas, Mute compris.
Couleurs sur la table NON testées : à vérifier sur la G3.

## Version 1.95
1. Le câble est reconnu quand Windows le nomme "Speakers (VB-Audio Virtual Cable)". Avant, seul "CABLE Input"
   comptait : rien ne se réglait et l'installateur reposait VB-CABLE à chaque fois.
2. Si le câble est la sortie son de Windows, G3 Control remet le casque.
3. "Mon casque" ne propose plus le câble. La première fois, la voix et le retour casque sont activés.
4. Les commandes USB ne changent pas.
Changement des périphériques par défaut NON testé sur Windows.

## Version 1.94
1. Soundboard automatique quand le câble est présent : micro et casque choisis seuls, voix mélangée.
2. Le câble devient le micro par défaut de Windows tant que G3 Control tourne. Quitter rend le vrai micro.
   Demande "Démarrer avec Windows". Option "Micro Discord automatique" sur la page Soundboard.
3. Le fader "Micro Windows" garde ton vrai micro.
4. Message clair quand Windows bloque l'accès au micro.
5. Les commandes USB ne changent pas.
Changement du micro par défaut NON testé sur Windows.

## Version 1.93
1. Nouveau logo partout : fichier, fenêtre, barre des tâches, près de l'horloge, menu de gauche, installateur.
2. Couleurs en bleu dans le logiciel et l'installateur.
3. Les commandes USB ne changent pas.

## Version 1.92
1. L'installateur pose VB-CABLE en même temps que G3 Control, s'il manque. Il faut Internet.
   Windows demande de confirmer, puis il faut redémarrer.
2. Les commandes USB ne changent pas.
Installation de VB-CABLE NON testée sur Windows.

## Version 1.91
1. Page Soundboard : bouton "Installer le câble virtuel". Il télécharge VB-CABLE sur le site officiel
   et lance son installation. Windows demande ton accord.
2. Choisir un micro active "Mélanger ma voix". Le câble ne figure pas dans la liste des micros.
3. Les commandes USB ne changent pas.
Téléchargement et installation NON testés sur Windows.

## Version 1.90
1. Nouvelle interface : vraies icônes des applis, piste vide avec un seul bouton, Mute rouge avec micro barré,
   état de Bruit et Monitoring visible, pads numérotés une fois, mise en page adaptée à la fenêtre,
   info-bulles en français.
2. Animations : fader depuis la table (100 ms), niveau audio, boutons (120 ms), bordure des pads,
   changement de page (150 ms), voyant de connexion. Option "Réduire les animations" dans Paramètres.
3. Nouveau moteur d'affichage qui dessine avec le processeur (plus d'OpenGL). Seules les zones qui changent
   sont redessinées.
4. La fenêtre est détruite quand l'appli va près de l'horloge. Le logiciel ne se relance plus.
5. Réduire la fenêtre la laisse dans la barre des tâches.
6. Un clic sur un pad vide ouvre le choix du son.
7. Les commandes USB envoyées à la table sont les mêmes qu'en 1.80.
Testé sous Wine (Linux), NON testé sur Windows ni sur la G3.

## Version 1.80
1. Couleur des boutons actifs corrigée. L'application envoyait un mauvais code à la table.
   Avec "Bleu" choisi, les pistes actives s'allumaient en rouge.
2. Voyant Mute activé par défaut. Même commande que MAONO Arena 3.3.2, piste par piste.
3. Le son coupé reste géré par Windows, piste par piste.
Non testé sur la table ni sur Windows.

G3 Control 1.70 (compilé, NON testé sur Windows ni sur la G3)
Voyants : désactivés d'office. La correction 1.60 n'a pas résolu le problème. Diagnostic guidé dans Paramètres
          (6 étapes, relecture des registres, résultat dans journal_hid.txt).
RAM     : réduire la fenêtre libère l'interface, comme la croix (mesures 1.30/1.50 : 74 Mo réduite, 13 à 14 Mo fermée).
Sauvegarde : G3Control-source-1.60.zip
