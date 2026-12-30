# Changements

<!--
Ce fichier est la seule source des notes de version. Il sert à trois endroits : la fenêtre "Quoi de neuf",
l'historique dans Réglages, et le texte de la release GitHub.

Pour une nouvelle version, ajoute en haut :

## Version X.Y
### Nouveautés
- **Titre court** : explication claire.
### Améliorations
### Corrections
### Performances
### Interface

Garde seulement les catégories utiles. Une ligne sans "- " devient une remarque en petit.
-->

## Version 3.13

### Corrections

- **Voix hachée en jouant** : le nettoyage du bruit a maintenant la même priorité que le micro, un jeu qui occupe le processeur ne coupe plus ta voix.
- **Micro réglé bas** : en « Fort », ta voix n'est plus effacée.
- **Voix mangée par le clavier** : pendant que tu parles, le filtre est plus doux pour garder tes mots.
- **Mots coupés** : la coupure entre les phrases est retirée. Un souffle continu s'entend un peu plus qu'en 3.12.

### Améliorations

- **Clavier** : entre tes phrases, il disparaît presque complètement en « Fort ».
- **Qualité du micro** : le volume poussé fort ne fait plus grésiller la voix.

## Version 3.12

### Nouveautés

- **Réduction du bruit refaite** : G3 nettoie lui même ta voix avec un réseau de neurones. Ventilateur, clavier, aspirateur et bruits de fond disparaissent presque complètement.
- **Deux niveaux** : « Léger » pour les vieux PC, « Fort » pour le meilleur résultat.
- **Silence entre les phrases** : en « Fort », G3 baisse encore le bruit quand tu ne parles pas.

### Améliorations

- **Un clic suffit** : le bouton Bruit active aussi l'envoi de ta voix. Choisis « CABLE Output » comme micro dans Discord ou dans ton jeu.
- **Tout reste sur ton PC** : rien n'est envoyé sur Internet.

### Performances

- **Mémoire** : le réseau n'est chargé que quand Bruit est allumé. En « Fort », compte environ 50 Mo de mémoire en plus et un peu de processeur.
- **Téléchargement** : plus gros, environ 13 Mo de plus, à cause du réseau.

## Version 3.11

### Interface

- **Toutes les tailles d'écran** : la fenêtre peut devenir toute petite ou remplir un écran 8K, tout rétrécit ou grandit avec elle.
- **Plus de texte coupé** : un texte trop long pour sa place s'écrit un peu plus petit.
- **Écrans très larges ou très hauts** : la page garde de bonnes proportions et reste au milieu.
- **Taille d'ouverture** : la fenêtre s'ouvre à une taille adaptée à ton écran, au milieu.
- **Menu près de l'horloge** : sur un petit écran, il rétrécit pour tenir entier.

### Performances

- **Grands écrans** : le dessin se partage entre plusieurs cœurs du processeur (mesuré en 4K sur 2 cœurs : environ deux fois plus rapide qu'avec un seul).
- **Lettres en 4K et 8K** : elles ont plus de place en mémoire et ne sont plus redessinées en boucle.

## Version 3.10
### Interface
- **Nouvelles animations de page** : l'ancienne page s'efface en glissant, la nouvelle arrive du côté de l'onglet et apparaît du haut vers le bas.
- **Menu du haut** : la pastille blanche s'étire vers l'onglet choisi.
- **Sous-menus** : les Réglages, les onglets RGB et la présentation du logiciel ont la même transition.
### Performances
- **Animations légères** : elles mélangent deux images déjà dessinées, quatre pixels à la fois, sans recalculer la page.

## Version 3.9
### Améliorations
- **Câble virtuel à jour** : G3 lit le site de VB-Audio et prend la dernière version tout seul.
### Corrections
- **Installateur** : il vérifie lui aussi la signature du câble virtuel avant de le lancer.

## Version 3.8
### Corrections
- **Câble virtuel** : avant de lancer son installateur, G3 vérifie la signature de son auteur. Un fichier modifié n'est pas lancé.

## Version 3.7
### Performances
- **Page RGB plus rapide** : la table s'affiche environ 3 fois plus vite. Les autres pages s'affichent aussi un peu plus vite.
- **Moins de mémoire, fenêtre ouverte** : le fond est gardé en petit, ce qui économise environ 2 à 5 Mo selon la taille de l'écran.
- **Cartes son** : G3 lit seulement leur nom, sans tester tous leurs formats à chaque ouverture.
- **Démarrer avec Windows** : l'interrupteur répond sans lancer un autre programme.
### Corrections
- **Journal** : il ne s'arrête plus quand il est plein, la raison d'un plantage est toujours notée.
- **Profil reçu de quelqu'un** : il ne peut plus faire contacter un autre ordinateur par Windows.

## Version 3.6
### Nouveautés
- **Fenêtre des nouveautés** : après une mise à jour, elle s'ouvre une fois et explique ce qui change.
- **Historique des mises à jour** : dans Réglages, partie Mise à jour, tu relis les notes de chaque version, même sans Internet.
### Améliorations
- **Trace en cas de plantage** : la raison est écrite dans le fichier journal_hid.txt.
### Corrections
- **Menu près de l'horloge** : il dit "Couper les sons", comme le reste du logiciel.
### Performances
- **Fenêtre ouverte mais pas active** : quand tu es sur une autre fenêtre, G3 lit la table et les volumes moins souvent.
- **Discord** : l'état de Discord n'est vérifié que sur la page Soundboard, qui l'affiche.
### Interface
- **Animations au clic** : un anneau part du bouton, de la piste coupée ou du pad qui démarre, puis s'efface.
- **Changement de page** : un trait de lumière file sous l'en-tête.

La table, les faders, les commandes USB et tes réglages enregistrés ne changent pas.

## Version 3.5
### Performances
- **Un seul redessin par page** : un changement de page redessine la fenêtre une seule fois, contre une dizaine de fois avant.
- **Présentation de départ** : elle ne se redessine plus en continu.
### Interface
- **Animations façon Apple retirées** : plus de ressorts, de pages et de blocs qui glissent, d'anneaux ni d'égaliseur sur les pads.
- **Nouvelles animations légères** : la pastille des onglets, les interrupteurs et le survol. Seul le petit élément touché bouge.
- **Thème et photo de la table** : ils changent d'un coup, sans fondu.

La table, les faders, les commandes USB et tes réglages enregistrés ne changent pas.

## Version 3.4
### Performances
- **Dessin deux fois plus rapide** : pendant les changements de page et les animations (mesuré : 12,9 ms puis 6,4 ms par image).
- **Fond calculé une fois** : il est ensuite recopié. La fenêtre ouverte prend environ 3 Mo de plus, rendus à la fermeture.
### Interface
- **Changement de page** : les blocs glissent et seul le texte apparaît en fondu.

La table, les faders, les commandes USB et tes réglages enregistrés ne changent pas.

## Version 3.3
### Performances
- **Niveaux sonores** : un niveau qui bouge ne redessine plus que la page qui le montre, 15 fois par seconde au plus, et 2 fois par seconde quand la fenêtre n'est pas active.
- **Mémoire rendue** : aussi quand la fenêtre reste ouverte sans qu'on s'en serve (inactive, ou 8 secondes sans souris ni clavier).
### Corrections
- **Changement de page** : plus de page vide pendant une image, tous les blocs arrivent ensemble.
- **Survol** : plus de rebond ni de texte qui tremble.
- **Onglets et réglages** : leurs noms restent lisibles pendant que la pastille glisse.

La table, les faders, les commandes USB et tes réglages enregistrés ne changent pas.

## Version 3.2
### Améliorations
- **Page Soundboard refaite** : trois cartes avec leur titre, des pads plus grands en couleur, des curseurs et des listes plus lisibles.
- **Menu près de l'horloge** : plus simple et sans les effets qui buguaient. La partie Lumières reste dans la page RGB.
### Corrections
- **Volume de ta voix** : la piste de ton micro affiche le même nombre que la page Soundboard.
- **Noms de sons** : les noms trop longs tiennent sur une ligne.
### Interface
- **Animations à ressort** : elles partent vite, se posent en douceur et suivent ta souris sans à-coup. Les vagues et les reflets sont retirés.

La table, les faders, les commandes USB et tes réglages enregistrés ne changent pas.

## Version 3.1
### Nouveautés
- **17 nouveaux thèmes** : 23 au total, avec Néon, Cyberpunk, Lave, Océan, Or, Galaxie, Matrix et d'autres.
### Interface
- **En-tête et boutons** : chaque thème a son dégradé et un fond avec des touches de lumière.
- **Changement de page** : les blocs arrivent l'un après l'autre, du côté de la page choisie.
- **Clic et survol** : une vague part du bouton cliqué, les boutons survolés se soulèvent avec un halo.
- **Mute et pads** : Mute envoie un anneau rouge, un pad qui joue brille et montre un petit égaliseur.

La table, les faders, les commandes USB et tes réglages enregistrés ne changent pas.

## Version 3.0
### Nouveautés
- **Page RGB en 3D** : la table (vue 3D ou vue du dessus) change avec tes réglages. Onglets Anneau, Pads, Mute, Mix et Touches.
- **Thème G3** : aux couleurs du logo, choisi par défaut. Le thème Minuit est remplacé par Sombre.
### Améliorations
- **Page Mixage** : les 4 pistes, leur volume, leur Mute, les 4 pads, Bruit et Retour casque au même endroit.
- **Réglages rangés** : en 5 catégories, Démarrage, Apparence, Table G3, Mise à jour et Utilisation du PC.
### Performances
- **Aucun redessin au repos** : mesuré sur Windows Server 2025 sans table, fenêtre fermée 0,7 Mo et 0 % de processeur.
### Interface
- **Interface entièrement nouvelle** : aux couleurs du logo, avec des animations courtes.

La table, les faders, les commandes USB et tes réglages enregistrés ne changent pas.

## Version 2.7
### Améliorations
- **Volume du micro** : G3 retient les pics de ta voix et met le câble virtuel à 100 %. Au test, une voix faible sort environ 8 fois plus fort à 970 % qu'à 100 %.
- **Niveau reçu par Discord** : une barre sous le volume du micro. G3 prévient si Discord écoute ton micro au lieu du câble.
### Performances
- **Fenêtre fermée, voix activée** : environ 40 % de processeur en moins et 0,7 Mo de mémoire en moyenne (mesuré sur Windows Server 2025 sans table).

La table, les faders et les commandes USB ne changent pas.

## Version 2.6
### Nouveautés
- **Menu près de l'horloge** : au clic droit, les quatre sons, le mute des pistes, les lumières, le mode jeu et la mise à jour.
- **Présentation de départ** : à la première installation, avec le choix du thème et un bouton "Passer".
- **Six thèmes** : Sombre, Minuit, Violet, Clair, Sakura, Menthe.
- **Mode jeu** : un jeu en plein écran sur le même écran ferme la fenêtre de G3.
### Performances
- **Mémoire sans fenêtre** : moins de 1 Mo (mesuré sur Windows Server 2025 sans table).

La table, les faders et les commandes USB ne changent pas.

## Version 2.5
### Nouveautés
- **Bouton lien sur chaque piste** : il envoie le son de la piste dans ton micro par le câble virtuel. Il suit le volume de la piste et se coupe avec Mute.

La table, les faders et les commandes USB ne changent pas. Testé sur Windows Server 2025.

## Version 2.4
### Améliorations
- **Pages Soundboard et Paramètres** : elles sont refaites. "Couper le soundboard" s'appelle maintenant "Couper les sons".
### Performances
- **Mémoire** : fenêtre fermée, le logiciel rend sa mémoire à Windows.

La table, les faders et les commandes USB ne changent pas.

## Version 2.3
### Nouveautés
- **Mise à jour automatique activée** : cette version est signée. Installe la à la main une fois, les suivantes sont proposées dans le logiciel.

## Version 2.2
### Nouveautés
- **Mise à jour automatique** : un bouton "Installer" apparaît quand une version sort. Le logiciel télécharge, vérifie la signature, installe puis se rouvre.

La table, les faders et les commandes USB ne changent pas.

## Version 2.1
### Nouveautés
- **Profil en un fichier** : "Exporter" crée MonG3.g3profil (réglages, lumières, volume du micro, sons) à copier sur une clé USB. "Importer" le reprend sur un autre PC.
### Corrections
- **Son effacé du PC** : il n'empêche plus d'exporter le reste.
### Performances
- **Mémoire** : fenêtre fermée, la liste des applications n'est relue que quand Windows signale un nouveau son, ou une fois par minute.

Les commandes USB ne changent pas.

## Version 2.0
### Améliorations
- **Volume micro jusqu'à 1000 %** : 150 % avant. Il agit sur la voix envoyée à Discord par le câble virtuel. Une voix poussée fort peut saturer.

Les commandes USB ne changent pas.

## Version 1.99
### Nouveautés
- **Micro au choix sur une piste** : le fader règle son volume, le bouton Mute le coupe, à l'écran et sur la table.
### Corrections
- **Micro retiré** : un micro retiré d'une piste coupée retrouve son son.
- **Son en cours** : il n'est plus coupé quand le logiciel réessaie d'ouvrir le micro.
- **Table ou micro débranché** : le son se rouvre tout seul.
- **Démarrer avec Windows** : la coche du menu près de l'horloge suit le réglage de la fenêtre.
- **Journal de mémoire** : il repart quand il est plein au lieu de s'arrêter.
- **Profil protégé** : il ne peut plus être à moitié écrit si le PC s'éteint.
- **Bouton Retirer** : il arrête aussi le son du pad.
### Performances
- **Mémoire** : les objets audio de Windows sont gardés, et la liste des périphériques n'est relue que quand un appareil change.

Les commandes USB ne changent pas.

## Version 1.98
### Nouveautés
- **Aucune touche** : le menu des touches de chaque pad la propose. Le pad reste utilisable à l'écran et sur la table.

Les commandes USB ne changent pas.

## Version 1.97
### Nouveautés
- **Arrêter un son** : un deuxième appui sur un pad pendant la lecture arrête son son. Les autres pads continuent.

Les commandes USB ne changent pas. Appui sur la table NON testé.

## Version 1.96
### Nouveautés
- **Couleur des pads sur la table** : la couleur choisie s'affiche, avec les 8 couleurs de la G3.

Les autres commandes USB ne changent pas, Mute compris. Couleurs sur la table NON testées : à vérifier sur la G3.

## Version 1.95
### Corrections
- **Câble virtuel reconnu** : aussi quand Windows le nomme "Speakers (VB-Audio Virtual Cable)".
- **Sortie son** : si le câble est la sortie son de Windows, G3 Control remet le casque.
- **Mon casque** : la liste ne propose plus le câble. La première fois, la voix et le retour casque sont activés.

Les commandes USB ne changent pas. Changement des périphériques par défaut NON testé sur Windows.

## Version 1.94
### Nouveautés
- **Soundboard automatique** : quand le câble est présent, micro et casque sont choisis seuls et la voix est mélangée.
- **Micro par défaut** : le câble devient le micro de Windows tant que G3 Control tourne. Quitter rend le vrai micro.
### Améliorations
- **Message micro bloqué** : un message clair quand Windows bloque l'accès au micro.

Les commandes USB ne changent pas. Changement du micro par défaut NON testé sur Windows.

## Version 1.93
### Interface
- **Nouveau logo** : fichier, fenêtre, barre des tâches, près de l'horloge, menu et installateur.
- **Couleurs en bleu** : dans le logiciel et l'installateur.

Les commandes USB ne changent pas.

## Version 1.92
### Améliorations
- **Câble virtuel avec l'installateur** : VB-CABLE est posé en même temps que G3 Control, s'il manque. Il faut Internet et redémarrer.

Les commandes USB ne changent pas. Installation de VB-CABLE NON testée sur Windows.

## Version 1.91
### Nouveautés
- **Installer le câble virtuel** : un bouton de la page Soundboard télécharge VB-CABLE sur le site officiel et lance son installation.
### Améliorations
- **Choix du micro** : il active "Mélanger ma voix". Le câble ne figure pas dans la liste des micros.

Les commandes USB ne changent pas. Téléchargement et installation NON testés sur Windows.

## Version 1.90
### Nouveautés
- **Réduire les animations** : une option dans Paramètres.
### Améliorations
- **Pad vide** : un clic ouvre le choix du son.
- **Barre des tâches** : réduire la fenêtre la laisse dans la barre des tâches.
### Performances
- **Nouveau moteur d'affichage** : il dessine avec le processeur et ne redessine que les zones qui changent.
- **Fenêtre fermée** : elle est détruite quand l'application va près de l'horloge.
### Interface
- **Nouvelle interface** : vraies icônes des applis, Mute rouge avec micro barré, info-bulles en français.
- **Animations** : fader, niveau audio, boutons, pads et changement de page.

Testé sous Wine (Linux), NON testé sur Windows ni sur la G3.

## Version 1.80
### Nouveautés
- **Voyant Mute** : activé par défaut, piste par piste.
### Corrections
- **Couleur des boutons actifs** : avec "Bleu" choisi, les pistes actives s'allumaient en rouge.

Non testé sur la table ni sur Windows.

## Version 1.70
### Améliorations
- **Diagnostic des voyants** : guidé dans Paramètres, en 6 étapes, avec le résultat dans journal_hid.txt. Les voyants sont désactivés d'office.
### Performances
- **Mémoire** : réduire la fenêtre libère l'interface, comme la croix.

Compilé, NON testé sur Windows ni sur la G3.
