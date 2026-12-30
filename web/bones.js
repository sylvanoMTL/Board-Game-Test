// The skeletons, one on each line: its two themes | English | French.
// First the 160 small ones, then the 160 medium ones, then the 160 big ones. The rules read this file too.
const BONES = `
0 15|A three-hour nap during the council, on video|Une sieste de trois heures au conseil municipal, filmée
0 8|Memoirs written by an unpaid intern|Des mémoires écrits par un stagiaire non payé
0 3|Sick leave on every sunny Friday for nine years|Un arrêt maladie chaque vendredi ensoleillé, depuis neuf ans
0 14|Working from home… from the bowling alley|Du télétravail… depuis le bowling
0 2|“Fluent in seven languages”: can say hello in two|« Parle sept langues » sur le CV, mais ne dit bonjour que dans deux
0 13|A coffee break that started in 2011|Une pause café commencée en 2011
0 9|Two hours late every day, always because of the same cow|Deux heures de retard tous les jours, à cause de la même vache
0 7|Employee of the month, elected alone, in a one-person office|Le titre d’employé du mois, dans un bureau sans personne d’autre
0 4|A cardboard figure at the desk, and nobody noticed for a year|Une silhouette en carton à sa place : en un an, personne n’a rien vu
0 6|Paid overtime for table football|Des heures supplémentaires payées pour jouer au baby-foot
1 5|A garden gnome moved ten metres into the neighbour’s land, every year|Un nain de jardin qui avance chaque année de dix mètres chez le voisin
1 12|A quarrel of eleven years about a hedge of forty centimetres|Onze ans de procès pour une haie de quarante centimètres
1 4|A doorbell that has sung the campaign song since 2009|Une sonnette qui chante l’hymne de campagne depuis 2009
1 8|A fake balcony painted on the wall for the photos|Un faux balcon peint sur le mur, pour les photos
1 10|A garage declared as a chapel|Un garage déclaré comme chapelle
1 14|Flat advert: “sea view”, with a poster of the sea|Un appartement loué « avec vue sur mer » : un poster de la mer
1 11|A tent in the living room, rented as “wild camping”|Une tente dans le salon, louée comme « camping sauvage »
1 3|Never repaired the lift, but recommended the stairs for health|Un ascenseur jamais réparé : « l’escalier, c’est bon pour la santé »
1 13|Barbecue on the balcony, and three visits from the fire brigade|Un barbecue sur le balcon, et trois visites des pompiers
1 0|A plumber still waiting for payment since the last century|Un plombier qui attend son argent depuis le siècle dernier
2 7|A diploma in “Applied Sciences” found in a cereal box|Un diplôme de « sciences appliquées » trouvé dans un paquet de céréales
2 8|A speech copied word for word, with the name of the other mayor|Un discours recopié mot pour mot, y compris le nom de l’autre maire
2 14|Homework of the children done by a robot, marked 4 out of 20|Les devoirs des enfants faits par un robot, notés 4 sur 20
2 6|A sick note for swimming, signed by the hamster|Un mot d’excuse pour la piscine, signé par le hamster
2 0|Four spelling mistakes in “education”|Quatre fautes d’orthographe dans le mot « éducation »
2 12|Cheated in the philosophy exam, on the question of honesty|Avoir triché au bac de philo, sur un sujet consacré à l’honnêteté
2 9|Failed the driving test nine times, then gave lessons|Neuf échecs au permis, puis un emploi dans une auto-école
2 13|A thesis on mashed potatoes, eleven pages with photos|Une thèse de onze pages sur la purée, photos comprises
2 15|Still a student card at the age of 58, for the cinema|Une carte d’étudiant encore utilisée à 58 ans, au cinéma
2 11|A geography prize, and a holiday in “Brussels, capital of Spain”|Un prix de géographie, puis des vacances à « Bruxelles, en Espagne »
3 13|A vegan with a loyalty card at the steakhouse|Un régime végétarien en public, et une carte de fidélité au grill
3 6|Ten years of gym membership, one visit: for the toilets|Dix ans d’abonnement à la salle de sport, une visite : pour les toilettes
3 7|Gives medical advice learnt from a hospital series|Des conseils médicaux appris dans une série télévisée
3 11|A sunbed tan sold as a mission in the tropics|Un bronzage en cabine présenté comme une mission sous les tropiques
3 9|A crutch used only to jump the queue|Une béquille qui ne sort que dans les files d’attente
3 14|Blood pressure of the dog published as one’s own|La tension artérielle du chien publiée à la place de la sienne
3 0|Allergic to dust, pollen and Mondays, certified by a vet|Une allergie au lundi, certifiée par un vétérinaire
3 8|A “cold” during each concert of the sister-in-law|Un « rhume » à chaque concert de la belle-sœur
3 2|Faints at the sight of a plaster, chairs the health committee|S’évanouir devant un pansement, et présider la commission santé
3 5|Hugs trees in public, sprays them in private|Câliner les arbres en public, et les arroser de désherbant en privé
4 14|Password of the town hall: 1234|Le mot de passe de la mairie : 1234
4 12|Forty false alarms, all because of a cat|Quarante fausses alertes, toutes à cause d’un chat
4 9|Locked outside the town hall in pyjamas, three times|Trois nuits à la porte de la mairie, en pyjama
4 5|A guard dog afraid of butterflies|Un chien de garde qui a peur des papillons
4 1|The keys of the city, lost in a bouncy castle|Les clés de la ville perdues dans un château gonflable
4 8|A secret passage shown to every school class|Un passage secret montré à toutes les classes en visite
4 6|Bodyguard hired to carry the tennis bag|Un garde du corps engagé pour porter son sac de tennis
4 11|Reported a “suspicious object”: a tourist|Un « objet suspect » signalé à la police : un touriste
4 13|An alarm on the fridge, against the family|Une alarme sur le frigo, contre la famille
4 0|The night watch, kept by a radio playing snores|Une ronde de nuit assurée par un enregistrement de ronflements
5 9|A huge SUV, hidden round the corner, and a bike for the photos|Un énorme 4x4 garé au coin de la rue, et un vélo pour les photos
5 1|A pool filled in the middle of a drought|Une piscine remplie en pleine sécheresse
5 13|Vegetables “from the garden”, with the price still on them|Des légumes « du jardin », avec l’étiquette du supermarché
5 14|Prints every email, then prints the reply “thank you”|Imprimer tous ses mails, même ceux qui disent « merci »
5 8|A plastic Christmas tree in the national forest, for the photo|Un sapin en plastique en pleine forêt, pour la photo
5 11|Threw a bottle at a dolphin, by mistake, twice|Une bouteille jetée sur un dauphin, par erreur, deux fois
5 7|A rain dance paid for, then a flood|Une danse de la pluie commandée, puis une inondation
5 0|A gardener paid to blow the leaves to the neighbours|Un jardinier payé pour souffler les feuilles chez les voisins
5 6|Golf balls in the nest of a protected swan|Des balles de golf dans le nid d’un cygne protégé
5 3|A compost bin so old that it has a name|Un bac à compost si vieux qu’il a reçu un prénom
6 9|The city marathon, finished by taxi|Le marathon de la ville terminé en taxi
6 14|Chess champion, with a phone in the sock|Une victoire aux échecs, grâce à un téléphone caché dans la chaussette
6 13|A pie-eating trophy won with a stunt double|Un concours de mangeurs de tartes gagné grâce à une doublure
6 15|Beat the retirement home at volleyball, and celebrated too much|Une victoire au volley contre la maison de retraite, fêtée trop fort
6 12|A red card at the match of the children, as a parent|Un carton rouge reçu au match des enfants, depuis les gradins
6 2|A judo black belt bought in a fancy-dress shop|Une ceinture noire de judo achetée dans un magasin de déguisements
6 11|A ski champion who has never seen snow|Un titre de champion de ski, sans avoir jamais vu la neige
6 8|Fell off the podium, without help, during the anthem|Une chute du podium, sans l’aide de personne, pendant l’hymne
6 7|A fishing record with a frozen fish|Un record de pêche battu avec un poisson surgelé
6 0|A whistle blown in the office to announce lunch|Un sifflet d’arbitre au bureau, pour annoncer le déjeuner
7 2|Thinks the Moon is lit by the town hall|Croire que la Lune est éclairée par la mairie
7 13|A “scientific study” on chocolate, with one participant|Une « étude scientifique » sur le chocolat, avec un seul cobaye
7 14|Asked for the internet to be sent by post|Une demande écrite pour recevoir internet par la poste
7 5|A volcano made for school that burnt the science room|Un volcan fabriqué pour l’école, qui a brûlé la salle de sciences
7 0|An invention prize for a spoon with a hole|Un prix d’invention reçu pour une cuillère percée
7 8|On television, to explain that dinosaurs were shy|Une émission entière pour expliquer que les dinosaures étaient timides
7 9|A time machine ordered online, and claimed as late|Une machine à remonter le temps, et une plainte pour livraison tardive
7 3|Every big decision checked with an astrologer|Chaque grande décision validée par une astrologue
7 12|Sued the weather forecast, and lost to a cloud|Un procès intenté à la météo, et gagné par un nuage
7 1|A telescope bought for the stars, aimed at the baker|Un télescope acheté pour les étoiles, braqué sur la boulangerie
8 13|Grandma’s secret recipe, copied from a pasta box|La recette secrète de mamie, copiée sur un paquet de pâtes
8 14|“Favourite novel”: the user manual of a dishwasher|« Roman préféré » : le mode d’emploi du lave-vaisselle
8 6|Snores at the opera, but in tune|Des ronflements à l’opéra, mais parfaitement justes
8 2|Quotes Victor Hugo a lot, always with football phrases|Citer souvent Victor Hugo, mais avec des phrases de footballeurs
8 12|A poem to the tax office, in place of the payment|Un poème envoyé aux impôts, à la place du chèque
8 11|Praised a painting at the museum: it was the fire plan|Un long éloge d’une œuvre du musée : c’était le plan d’évacuation
8 10|A harp in the office, never played, renewed every year|Une harpe au bureau, jamais touchée, mais remplacée chaque année
8 0|Sings the anthem with the words of a yoghurt advert|Chanter l’hymne national avec les paroles d’une pub de yaourt
8 7|Portrait with a book held upside down|Un portrait officiel avec un livre tenu à l’envers
8 15|A rock band with the pensioners, forbidden by the neighbours|Un groupe de rock monté avec des retraités, et interdit par les voisins
9 12|Parking fines that vanished, all on the same Tuesday|Cent douze contraventions disparues, toutes le même mardi
9 10|Caught without a bus ticket, 47 times|47 contrôles dans le bus, 47 fois sans ticket
9 14|Follows the GPS, even into the lake|Obéir toujours au GPS, jusque dans le lac
9 13|A pizza delivered by the official car, with the siren|Une pizza livrée en voiture officielle, avec la sirène
9 6|Inaugurated a cycle lane, then fell on it|Une piste cyclable inaugurée à plat ventre
9 4|Drives with a dummy, to use the car-pool lane|Un mannequin sur le siège passager, pour prendre la voie de covoiturage
9 5|An electric scooter taken to go to the lift|Une trottinette électrique pour aller du bureau à l’ascenseur
9 0|Missed the train for the “Day of Punctuality”|Un train raté pour aller à la « Journée de la ponctualité »
9 11|Got lost in the only street of the village, with a map|Se perdre, avec un plan, dans un village qui n’a qu’une rue
9 3|Races of electric wheelchairs in the corridors of the town hall|Des courses de fauteuils électriques dans les couloirs de la mairie
10 4|Tax return “eaten by the dog”, nine years in a row|Une déclaration d’impôts « mangée par le chien », neuf ans de suite
10 5|The goldfish declared as a dependent child|Le poisson rouge déclaré comme enfant à charge
10 13|Restaurant bills for one person and eleven desserts|Des notes de restaurant pour une seule personne et onze desserts
10 14|A gold tooth declared as a second home|Une dent en or déclarée comme résidence secondaire
10 0|A tie bought as “protective equipment”|Une cravate achetée comme « équipement de protection »
10 8|A receipt for a circus, filed under “staff meeting”|Une facture de cirque, classée en « réunion d’équipe »
10 9|Kilometres paid between the bedroom and the kitchen|Des frais kilométriques entre la chambre et la cuisine
10 2|Never learnt the seven times table, runs the budget|Préparer le budget de la ville sans connaître la table de sept
10 6|Bets on snail races, with the coffee money|Des paris sur des courses d’escargots, avec l’argent des cafés
10 11|Four thousand pieces of hotel soap in the cupboard|Quatre mille savons d’hôtel dans le placard
11 0|A “crisis meeting” spent in a deckchair|Une « réunion de crise » passée dans un transat
11 8|A postcard “from Rome”, with a stamp from here|Une carte postale « de Rome », postée au coin de la rue
11 14|Holiday photos with a green screen, badly cut|Des photos de vacances sur fond vert, mal détourées
11 13|The buffet of the twin town, finished in one night, no witness|Le buffet de la ville jumelée englouti en une nuit, sans témoin
11 4|Asked for by three hotels, for the towels|Trois hôtels à la recherche de leurs peignoirs
11 9|A caravan parked for six years in front of “No parking”|Une caravane garée six ans devant un panneau « Stationnement interdit »
11 5|Fed crisps to the penguins, on camera|Des chips données aux pingouins, devant les caméras
11 7|Got sunstroke at the North Pole|Une insolation au pôle Nord
11 12|Gave tourists the wrong way, for years, for fun|Des années à envoyer les touristes dans la mauvaise direction
11 3|Seasick on a pedalo, and rescued by helicopter|Le mal de mer sur un pédalo, et un sauvetage en hélicoptère
12 14|A complaint against a robot that won at draughts|Une plainte contre un robot qui gagnait toujours aux dames
12 13|A yoghurt stolen from the office fridge, and a witness|Un yaourt volé dans le frigo du bureau, devant témoin
12 2|Bribed a teacher with a macaroni necklace|Une institutrice corrompue avec un collier de nouilles
12 9|Blamed the horse for speeding, in a car|Un excès de vitesse en voiture, mis sur le dos d’un cheval
12 15|Cheats at bingo, against a grandmother of 94|Tricher au loto contre une dame de 94 ans
12 8|A library book, 31 years late|Un livre de bibliothèque rendu avec 31 ans de retard
12 6|Moves the ball at petanque, with the foot|Pousser sa boule avec le pied, à la pétanque
12 4|A false moustache in the police file|Une fausse moustache sur sa photo au commissariat
12 0|A witness statement for a friend, and the friend was a parrot|Un faux témoignage pour un ami, et l’ami était un perroquet
12 10|A fine paid in one-cent coins, by lorry|Une amende payée en pièces d’un centime, livrées par camion
13 5|“Local honey”, from a factory ten thousand kilometres away|Du « miel local », récolté à dix mille kilomètres
13 8|Pineapple on the pizza of the Italian ambassador|De l’ananas sur la pizza de l’ambassadeur d’Italie
13 2|Told children that spaghetti grows on trees|Avoir dit aux enfants que les spaghettis poussent sur les arbres
13 3|Salad at noon in public, five kebabs at midnight|Une salade à midi devant les caméras, cinq kebabs à minuit
13 0|The last biscuit, taken during the strike negotiations|Le dernier biscuit volé pendant les négociations de grève
13 11|Wine tasting without spitting, twenty-two glasses|Une dégustation de vingt-deux vins, sans rien recracher
13 7|Tried to patent the sandwich|Une demande de brevet pour l’invention du sandwich
13 12|A chewing gum under the judge’s table|Un chewing-gum collé sous la table du juge
13 9|Eats a whole camembert on the morning bus|Un camembert entier mangé chaque matin dans le bus de 8 heures
13 6|A cheese-rolling race won with the elbows|Une course au fromage, gagnée à coups de coude
14 8|Ten thousand fake followers, all with the same photo|Dix mille faux abonnés, tous avec la même photo
14 10|Town hall pens sold on the internet|Les stylos de la mairie revendus sur internet
14 15|Asks the grandchildren to “print the internet”|Demander à ses petits-enfants d’« imprimer internet »
14 0|Sent “I hate meetings” to the whole meeting|« Je déteste cette réunion », envoyé à toute la réunion
14 2|Seven payments to an unknown prince, met by email|Sept virements à un prince inconnu, rencontré par mail
14 11|A one-star review for the sea: “too wet”|Une étoile sur cinq donnée à la mer : « trop mouillée »
14 3|Phone dropped in the toilet, live on the radio|Un téléphone tombé dans les toilettes, en direct à la radio
14 4|One click on “win a camel”, and one camel delivered|Un clic sur « Gagnez un chameau », et un chameau livré à la maison
14 12|A love letter sent to the lawyer of the other side|Un message d’amour envoyé par erreur à l’avocat adverse
14 6|Beat a child of six at a video game, and shouted|Une victoire au jeu vidéo contre un enfant de six ans, criée à la fenêtre
15 9|A senior discount card at the age of 32|Une carte de réduction senior à 32 ans
15 13|Takes the best biscuits at the pensioners’ club, then leaves|Prendre les meilleurs gâteaux du club des aînés, puis s’en aller
15 6|Too much ambition at the tea dance: twelve people on the floor|Un pas de danse trop ambitieux au thé dansant : douze chutes
15 14|Grandfather’s account used to play online poker|Le compte du grand-père utilisé pour jouer au poker en ligne
15 0|Tired since the first day of work, and wrote it down daily|Une fatigue qui dure depuis le premier jour de travail
15 1|Promised grandma a room, gave her the shed|Une chambre promise à mamie : c’était la cabane du jardin
15 8|Fake grey hair to look wise|De faux cheveux gris pour avoir l’air sage
15 12|Cut the queue at the chemist, in front of eleven grannies|Onze mamies doublées dans la file de la pharmacie
15 3|Borrowed a grandfather’s false teeth, for a photo|Le dentier d’un grand-père, emprunté pour une photo
15 10|A birthday cheque from grandma, cashed twice|Le chèque d’anniversaire de mamie encaissé deux fois
0 10|A parrot paid as special adviser|Un perroquet payé comme conseiller spécial
0 4|The family poodle, paid as a bodyguard|Le caniche de la famille, payé comme garde du corps
0 15|A cousin employed for twelve years, seen once, at lunch|Un cousin employé pendant douze ans, vu une seule fois, à la cantine
0 8|An official drummer for each entrance in a room|Un joueur de tambour officiel, pour annoncer chacune de ses entrées
0 2|Eleven advisers to choose the colour of the tie|Onze conseillers pour choisir la couleur d’une cravate
0 13|A full-time taster of croissants|Un emploi à plein temps de goûteur de croissants
0 14|A job interview won by the candidate’s hologram, and hired|Un hologramme embauché après un très bon entretien
0 11|The “Minister of Beaches” of a city without a beach|Un « responsable des plages » dans une ville sans plage
0 6|An assistant paid to lose at tennis|Un assistant payé pour perdre au tennis
0 9|A driver for the driver of the driver|Un chauffeur pour le chauffeur du chauffeur
1 3|Social housing with a jacuzzi, for oneself|Un logement social avec jacuzzi, réservé à son usage
1 5|A building permit for the doghouse: three floors and a lift|Un permis de construire pour la niche : trois étages et un ascenseur
1 8|A palace listed as a “small garden shed”|Un palais déclaré comme « petit abri de jardin »
1 10|Rent paid by the city for a holiday tree house|Une cabane dans les arbres, au loyer payé par la ville
1 4|A drawbridge at home, to avoid the voters|Un pont-levis à la maison, pour éviter les électeurs
1 14|A smart home that obeys only the ex|Une maison connectée qui n’obéit qu’à son ex
1 0|A whole street renamed after the hairdresser, for a haircut|Une rue au nom de son coiffeur, contre une coupe gratuite
1 15|A flat promised to eleven families, all on the same day|Un appartement promis à onze familles, le même jour
1 11|The town hall attic rented to tourists, breakfast included|Le grenier de la mairie loué aux touristes, petit déjeuner compris
1 12|Moved the neighbour’s house by two metres, at night|La maison du voisin déplacée de deux mètres, pendant la nuit
2 1|A school with their name on it, but no roof|Une école à son nom, mais sans toit
2 13|School lunches by the brother-in-law’s pizzeria|La cantine confiée à la pizzeria du beau-frère
2 0|A teacher of ancient Martian, paid for six years|Six ans de salaire pour un professeur de martien ancien
2 9|The school bus used to move the piano, with the pupils|Le bus scolaire réquisitionné pour déménager un piano, élèves compris
2 12|Exam questions sold with a free pen|Les sujets d’examen vendus, avec un stylo offert
2 6|Swimming lessons in a school without a pool, on the carpet|Des cours de natation sans piscine, sur la moquette
2 14|300 computers for the schools, all calculators|300 ordinateurs pour les écoles : c’étaient des calculatrices
2 7|A lab for pupils, used to brew beer|Un laboratoire scolaire qui sert à brasser de la bière
2 8|A corrected dictionary: “genius: see their name”|Un dictionnaire corrigé, où « génie » renvoie à son nom
2 10|A scholarship for gifted pupils, given to the cat|Une bourse d’excellence attribuée au chat
3 7|A miracle vaccine made of herbal tea|Un vaccin miracle à base de tisane
3 6|The maternity ward used as a private spa|La maternité transformée en spa privé, chaque dimanche
3 9|An ambulance to avoid the traffic jams|Une ambulance empruntée pour éviter les embouteillages
3 4|A thousand masks delivered: for carnival|Mille masques livrés à l’hôpital : des masques de carnaval
3 0|A brother-in-law as chief surgeon: he is a butcher|Un beau-frère nommé chirurgien : il est boucher
3 10|Vitamin pills for the city: they were sweets|Des vitamines pour toute la ville : c’étaient des bonbons
3 13|Hospital meals bought from an airline, after the flight|Des repas d’hôpital rachetés à une compagnie aérienne, après le vol
3 14|Every patient file, on a USB stick lost in a pub|Tous les dossiers médicaux sur une clé USB oubliée au bar
3 2|A “doctor” title for a course on massages for cats|Un titre de « docteur » après un stage de massage pour chats
3 11|A medical trip to a beach, for forty healthy friends|Une cure à la plage pour quarante amis en pleine forme
4 14|Security cameras aimed at the neighbour’s garden|Des caméras de sécurité braquées sur le jardin du voisin
4 12|A criminal record lost in a very small fire|Un casier judiciaire perdu dans un tout petit incendie
4 0|Night patrols by a team of ventriloquists|Des patrouilles de nuit confiées à des ventriloques
4 9|A tank bought second-hand, to go shopping|Un char d’assaut d’occasion, pour faire les courses
4 8|The police band sent to each family wedding|La fanfare de la police à chaque mariage de la famille
4 10|A “secret budget” found: it was for fireworks at home|Un budget « secret-défense » dépensé en feux d’artifice chez soi
4 5|Police horses rented for children’s birthdays|Les chevaux de la police loués pour des anniversaires
4 6|A riot squad to win back a football from the neighbour|Une brigade entière envoyée récupérer un ballon chez le voisin
4 13|Bulletproof glass around the cheese|Une vitre blindée autour du plateau de fromages
4 7|A lie detector that rings at the first “hello”|Un détecteur de mensonges qui sonne dès le premier « bonjour »
5 9|A car park built over protected frogs|Un parking construit sur des grenouilles protégées
5 11|The last bear of the region, rented for selfies|Le dernier ours de la région loué pour des selfies
5 10|Wind turbines plugged in, to look as if they turned|Des éoliennes branchées sur le secteur, pour faire semblant de tourner
5 13|Grass painted green before each visit|La pelouse peinte en vert avant chaque visite
5 7|A river declared clean by a plastic fish|Une rivière déclarée propre par un poisson en plastique
5 8|A thousand trees planted, all with the roots in the air|Mille arbres plantés, tous les racines en l’air
5 0|A “zero waste” week that filled nine lorries|Une semaine « zéro déchet » qui a rempli neuf camions
5 1|The recycling bins emptied into the opponent’s garden|Les poubelles de tri vidées dans le jardin d’en face
5 14|A carbon-neutral campaign, with a jet for the leaflets|Une campagne « neutre en carbone », avec un jet pour les tracts
5 12|Bees taken to court for noise|Des abeilles poursuivies en justice pour tapage nocturne
6 13|A football match bought for twelve hams|Un match de football acheté contre douze jambons
6 3|A running champion with a very small motor|Un record de course à pied battu avec un tout petit moteur
6 1|An Olympic pool, three metres long|Une piscine olympique de trois mètres
6 12|A match refereed by their own brother-in-law, and won 14 to 0|Un match arbitré par son propre beau-frère, et gagné 14 à 0
6 10|A budget for skiing in a city without a hill|Un budget pour le ski dans une ville toute plate
6 2|The gym of the school, booked for their nap|Le gymnase de l’école réservé pour sa sieste
6 14|Votes for “sportsperson of the year”, all from their kitchen|Le prix de « l’athlète de l’année », avec 900 voix venues de sa cuisine
6 9|A bicycle race sent through their garden, to sell ice cream|Une course cycliste détournée par son jardin, pour y vendre des glaces
6 0|A team of eleven goalkeepers, all from the family|Une équipe de onze gardiens de but, tous de la famille
6 11|A golf course on the airport runway|Un parcours de golf aménagé sur la piste de l’aéroport
7 11|A study trip about snow, on a beach|Un voyage d’étude sur la neige, à la plage
7 10|A space programme: one trampoline|Un programme spatial composé d’un seul trampoline
7 8|A dinosaur skeleton made of chicken bones|Un squelette de dinosaure en os de poulet
7 0|A research centre on naps, with forty researchers asleep|Un centre de recherche sur la sieste, quarante chercheurs endormis
7 13|The clone of the prize-winning cow: a goat|Le clone de la vache médaillée : une chèvre
7 5|A machine to make clouds, which made only foam|Une machine à nuages qui a rempli la ville de mousse
7 14|The artificial intelligence of the town hall: it was Gérard, in the cellar|L’intelligence artificielle de la mairie : c’était Gérard, à la cave
7 9|A flying car, tested from the roof|Une voiture volante, essayée depuis un toit
7 2|A Nobel Prize, spelt “Nobbel”|Un prix Nobel encadré au bureau, écrit « Nobbel »
7 4|A robot policeman that arrested the fountain|Un robot policier qui a arrêté la fontaine
8 12|A painting from the museum, in the bathroom at home|Un tableau du musée retrouvé dans la salle de bains
8 10|A festival with invoices, but no artists|Un festival avec des factures, mais sans artistes
8 11|Their own statue, paid by the city, with more hair|Sa propre statue, payée par la ville, avec plus de cheveux
8 0|A film about their life, with the prize for best actor|Un film sur sa propre vie, avec le prix du meilleur rôle
8 2|The library emptied to make a dance floor|La bibliothèque vidée pour en faire une piste de danse
8 13|A butter sculpture, bought in August|Une sculpture en beurre, achetée en août
8 4|A masterpiece “restored” with a felt pen|Un chef-d’œuvre « restauré » au feutre
8 15|The brass band replaced by a kazoo, to save money|La fanfare remplacée par un seul mirliton, par économie
8 14|A concert in playback, with the wrong tape|Un concert en playback, avec la mauvaise cassette
8 9|The tram delayed by an opera about their childhood|Un tram arrêté pour laisser passer un opéra sur son enfance
9 5|A helicopter to go and buy the bread|Un hélicoptère pour aller chercher le pain
9 10|A roundabout paid for three times, never built|Un rond-point payé trois fois, jamais construit
9 0|A bus stop moved right under their window|Un arrêt de bus déplacé juste sous sa fenêtre
9 11|A cable car between their house and the café|Un téléphérique entre sa maison et le café
9 4|A button to get all the lights green, and red for the others|Un bouton pour avoir tous les feux au vert, et les autres au rouge
9 1|A motorway exit that leads to their garage|Une sortie d’autoroute qui mène droit à son garage
9 8|A metro line with one station|Une ligne de métro avec une seule station
9 13|Potholes filled with mashed potatoes|Des nids-de-poule rebouchés à la purée
9 14|An app for the buses that shows only the horoscope|Une application de bus qui ne donne que l’horoscope
9 6|Official car entered in a rally, second place|La voiture officielle inscrite à un rallye, et arrivée deuxième
10 11|A forgotten account on an island, and the island too|Un compte oublié sur une île, et l’île avec
10 12|A tax inspector locked in the archives “by mistake”|Un contrôleur des impôts enfermé aux archives « par erreur »
10 13|A tax on soup, except their own brand|Une taxe sur la soupe, sauf celle de sa marque
10 5|A yacht declared as a “floating flower bed”|Un yacht déclaré comme « jardinière flottante »
10 14|Tax money placed in a virtual coin called “Trust Me”|L’argent des impôts placé dans la monnaie virtuelle « Fais-moi confiance »
10 6|The city’s savings on a horse called “Certainty”|Les économies de la ville misées sur un cheval nommé « Certitude »
10 8|Ten gold-plated staplers, one for each finger|Dix agrafeuses plaquées or, une pour chaque doigt
10 0|Their own salary raised by mistake, eleven times|Son salaire augmenté par erreur, onze fois
10 3|A massage chair bought as “medical equipment for the public”|Un fauteuil de massage acheté comme « matériel médical »
10 1|The tax on windows, cancelled the day before building a conservatory|La taxe sur les fenêtres supprimée la veille de la pose de sa véranda
11 3|A holiday paid by a “friend” whose name is forgotten|Des vacances payées par un « ami » dont le nom lui échappe
11 12|A twin town chosen for its casino|Une ville jumelée choisie pour son casino
11 8|A “historic castle” built last March|Un « château médiéval » construit en mars dernier
11 9|A cruise to study the river, around the world|Une croisière autour du monde, pour étudier la rivière locale
11 14|Five hundred five-star reviews of their hotel, all written at home|Cinq cents avis cinq étoiles sur son hôtel, tous écrits à la maison
11 5|Sand stolen from the public beach, for the cat|Le sable de la plage publique dans la litière du chat
11 13|A gastronomic mission: 40 restaurants, one report, two lines|Une mission gastronomique : 40 restaurants, un rapport de deux lignes
11 0|A travel agency hidden in the job centre|Une agence de voyages cachée dans l’agence pour l’emploi
11 7|A sea monster in the lake: their uncle, in a costume|Le monstre du lac : c’était son oncle, en costume
11 10|The tourist tax, paid in cocktails|La taxe de séjour encaissée en cocktails
12 0|A judge hired as babysitter, just before the trial|Une juge engagée comme baby-sitter, juste avant le procès
12 14|Evidence lost in a video game, level 7|Des preuves perdues dans un jeu vidéo, au niveau 7
12 8|A fake lawyer with a real wig|Un faux avocat avec une vraie perruque
12 13|A jury softened with 200 crêpes|Un jury attendri par 200 crêpes
12 9|Community service done by a double, with congratulations|Des travaux d’intérêt général faits par un sosie, avec les félicitations
12 4|An alibi signed by eleven people called John|Un alibi signé par onze personnes qui s’appellent toutes Jean
12 15|An inheritance from an aunt who is still alive, and angry|L’héritage d’une tante encore en vie, et très fâchée
12 2|A law degree obtained by losing a trial|Un diplôme de droit obtenu en perdant un procès
12 5|A scarecrow called to the witness stand|Un épouvantail appelé à la barre comme témoin
12 6|A bet on their own trial, won|Un pari gagné sur l’issue de son propre procès
13 3|A sausage with everything in it, even a watch|Une saucisse où l’on trouve de tout, même une montre
13 10|The Christmas chocolate of the schools, in their own freezer|Les chocolats de Noël des écoles, retrouvés dans son congélateur
13 5|A “organic” label printed at home|Un label « bio » imprimé à la maison
13 1|A restaurant in their kitchen, with eleven stars drawn by hand|Un restaurant dans sa cuisine, avec onze étoiles dessinées à la main
13 9|A lorry of oysters for a “snack in the office”|Un camion d’huîtres commandé pour un « goûter au bureau »
13 11|The town speciality: a frozen lasagne from next door|La spécialité locale : des lasagnes surgelées de la ville d’à côté
13 4|“Surely edible” mushrooms, tested on the interns|Des champignons « sûrement comestibles », testés sur les stagiaires
13 7|Square tomatoes that bounce|Des tomates carrées qui rebondissent
13 12|Sued for theft of recipe by a cheese factory founded in 1720|Un procès pour vol de recette, intenté par une fromagerie fondée en 1720
13 8|A cake for 2,000 people, eaten before the party|Un gâteau pour 2 000 personnes, fini avant la fête
14 12|All their promises deleted from the internet, one Sunday|Toutes ses promesses effacées d’internet, un dimanche
14 4|A hacker of 11 paid in ice cream|Un pirate informatique de 11 ans, payé en glaces
14 0|Their speeches written by the autocomplete of a phone|Ses discours écrits par le correcteur automatique de son téléphone
14 8|A town website that plays their songs, without a stop button|Un site de la mairie qui joue ses chansons, sans bouton pour arrêter
14 2|Internet for schools: a very long cable, not plugged in|Internet dans les écoles : un très long câble, jamais branché
14 5|A server room heated to grow bananas|La salle des serveurs utilisée pour faire pousser des bananes
14 10|A town app for the price of a rocket, that only says “soon”|Une application au prix d’une fusée, qui n’affiche que « bientôt »
14 3|Medical advice sent by a chatbot trained on recipes|Un robot médecin formé sur des recettes de cuisine
14 15|Eight hundred pensioners signed up by force on a skateboard forum|Huit cents retraités inscrits de force sur un forum de skate
14 9|The town’s email service: a postman hidden behind the screen|La messagerie de la mairie : un facteur caché derrière l’écran
15 10|A full pension from the age of 35|Une retraite à taux plein touchée dès 35 ans
15 1|A retirement home rented as a disco, at night|Une maison de retraite louée comme discothèque, la nuit
15 3|Walking sticks sold to pensioners: they were branches|Des cannes vendues aux retraités : c’étaient des branches
15 11|A trip for the elderly to “Venice”: a flooded car park|Un voyage à « Venise » pour les aînés : un parking inondé
15 13|The meal for the elderly: soup, soup, and soup for dessert|Le banquet des aînés : soupe, soupe, et soupe en dessert
15 6|A bingo rigged for their mother|Un loto truqué en faveur de sa mère
15 14|A pension application that takes 41 years to load|Un formulaire de retraite en ligne qui met 41 ans à se charger
15 0|Two pensions, for a job never done|Deux retraites, pour un métier jamais exercé
15 8|Their autobiography prescribed to pensioners against insomnia|Son autobiographie prescrite aux retraités contre l’insomnie
15 12|Sixty blank papers signed by a granny, for “a raffle”|Soixante feuilles blanches signées par une mamie, pour « une tombola »
0 12|A closed factory, and its machines in their garage|Une usine fermée, et toutes les machines dans son garage
0 10|Nine hundred jobs created, all for the same person|Neuf cents emplois créés, tous pour la même personne
0 4|A company of ghosts, with a very real payroll|Une entreprise de fantômes, payés avec de vrais salaires
0 14|A whole department replaced by a rubber stamp and a hamster|Un service entier remplacé par un tampon et un hamster
0 15|The unemployed counted as “on a very long holiday”|Les chômeurs comptés comme « en très longues vacances »
0 9|Two thousand workers paid to dig a hole, and fill it|Deux mille ouvriers payés pour creuser un trou, puis le reboucher
0 11|The job centre sold, and turned into a cocktail bar|L’agence pour l’emploi vendue, et transformée en bar à cocktails
0 2|A training school for unicorn tamers, 600 graduates|Une école de dresseurs de licornes, 600 diplômés
0 13|Workers paid in turnips for a whole winter|Des ouvriers payés en navets, tout un hiver
0 6|The strike fund bet on a table tennis match|La caisse de grève misée sur un match de ping-pong
1 4|Flats made of cardboard, already rented|Des appartements en carton, déjà loués
1 10|A tower of 30 floors, with the money for 60|Une tour de 30 étages, facturée 60
1 5|A whole district built on a swamp, and sinking|Un quartier entier bâti sur un marais, et qui s’enfonce
1 9|Three hundred flats delivered without a door|Trois cents logements livrés sans porte d’entrée
1 11|The cemetery sold as a “very quiet neighbourhood”|Le cimetière vendu comme un « quartier très calme »
1 12|The same house sold to nineteen couples, all invited to dinner|La même maison vendue à dix-neuf couples, tous invités le même soir
1 8|A leaning tower, presented as a tribute to Pisa|Une tour qui penche, présentée comme un hommage à Pise
1 7|Housing on the Moon, with three months of deposit|Des logements sur la Lune, avec trois mois de caution
1 14|A whole street that existed only on the computer|Une rue entière qui n’existait que sur l’ordinateur
1 3|Asbestos sold as “vintage snow”|De l’amiante vendu comme « neige décorative d’époque »
2 13|Diplomas sold with the menu of the day|Des diplômes vendus avec le menu du jour
2 10|A university with 4,000 students, all invented, all brilliant|Une université de 4 000 étudiants, tous inventés, tous brillants
2 11|The money of the school ski trips, in their own ski trip|L’argent des classes de neige, dépensé dans ses propres vacances au ski
2 1|Six schools sold to make one car park, always empty|Six écoles vendues pour faire un parking, toujours vide
2 14|A robot as headmaster, which expelled everybody|Un robot nommé proviseur, qui a renvoyé tout le monde
2 0|Pupils sent to pick their grapes, as “botany”|Des élèves envoyés faire ses vendanges, en guise de « travaux pratiques »
2 12|A bought doctorate, on “Honesty in politics”|Un doctorat acheté, sur le thème de l’honnêteté en politique
2 3|Expired syrup served as dessert in the canteens, for a year|Du sirop périmé servi en dessert à la cantine, pendant un an
2 7|Textbooks where two and two make “about five”|Des manuels scolaires où deux et deux font « à peu près cinq »
2 8|A history book where Columbus has their name|Un livre d’histoire où Christophe Colomb porte son nom
3 10|The hospital almost sold to a casino|L’hôpital presque vendu à un casino
3 7|The medicine of the whole region: peppermints|Le médicament de toute la région : c’étaient des pastilles à la menthe
3 0|Forty surgeons, thirty-nine of them actors|Quarante chirurgiens, dont trente-neuf comédiens
3 9|Ambulances sold to an ice cream seller, with the siren|Les ambulances vendues à un marchand de glaces, sirènes comprises
3 1|A clinic built upside down, and opened anyway|Une clinique construite à l’envers, inaugurée quand même
3 14|The next appointment with a doctor: in 2091|Le prochain rendez-vous chez le médecin : en 2091
3 13|The hospital kitchen, secretly a luxury restaurant|Un restaurant de luxe clandestin dans la cuisine de l’hôpital
3 5|Medicine poured in the lake: the trout never sleep now|Des médicaments versés dans le lac : les truites ne dorment plus
3 12|Laughing gas in the council, on the day of the budget|Du gaz hilarant au conseil, le jour du vote du budget
3 6|A doping laboratory for the children’s sack race|Un laboratoire de dopage pour la course en sac des enfants
4 14|Microphones in the flowerpots of every rival|Des micros dans les pots de fleurs de tous les rivaux
4 12|A burglary at home, organised by themselves|Un cambriolage à son domicile, organisé par ses propres soins
4 0|A private army of 200 accountants|Une milice privée de 200 comptables
4 8|The police replaced by mimes for two months|La police remplacée par des mimes pendant deux mois
4 10|A surveillance satellite, to find their keys|Un satellite espion, pour retrouver ses clés
4 11|A prison with a spa, fully booked two years ahead|Une prison avec spa, qui affiche complet deux ans à l’avance
4 9|A submarine bought for a city far from the sea|Un sous-marin acheté par une ville sans mer
4 13|The secret plans of the city, used to wrap fish|Les plans secrets de la ville utilisés pour emballer du poisson
4 3|Fire engines filled with their lemonade|Les camions de pompiers remplis de sa limonade
4 7|An invisible wall, paid for by the metre|Un mur invisible, payé au mètre
5 13|A toxic dump sold as a vegetable garden|Une décharge toxique vendue comme potager
5 0|The town forest turned into matches|La forêt communale transformée en allumettes
5 7|A solar power plant built in a cave|Une centrale solaire construite dans une grotte
5 11|The river sold by the bottle, then sold back to the city|La rivière vendue en bouteilles, puis revendue à la ville
5 10|A tax for clean air, spent on a bigger chimney|La taxe pour l’air pur, dépensée pour agrandir une cheminée
5 9|Nuclear waste stored in the lost property office|Des déchets radioactifs rangés aux objets trouvés
5 12|The last whale of the country, declared as a boat, and fined|La dernière baleine du pays, déclarée comme bateau, puis verbalisée
5 8|A mountain removed, because it hid the sunset|Une montagne rasée, parce qu’elle cachait le coucher du soleil
5 3|Factory smoke sold as “thermal steam”|La fumée de l’usine vendue comme « vapeur thermale »
5 1|A nature reserve full of plastic animals and one real villa|Une réserve naturelle : animaux en plastique, et une vraie villa
6 10|A stadium for twelve million, seen by nobody|Un stade payé douze millions, que personne n’a jamais vu
6 12|The world championship, bought by catalogue|La Coupe du monde achetée sur catalogue
6 0|A national team made of people who owe them money|Une équipe nationale composée de gens qui lui doivent de l’argent
6 11|Olympic Games announced, without telling the Olympic committee|Des Jeux olympiques annoncés, sans prévenir le comité olympique
6 3|A gold medal for a horse that had drunk 40 coffees|Une médaille d’or pour un cheval qui avait bu 40 cafés
6 14|The final of the championship, secretly played by a computer|La finale du championnat, jouée en secret par un ordinateur
6 4|The stadium turnstiles, connected to their piggy bank|Les entrées du stade reliées directement à sa tirelire
6 5|A ski slope in the desert, with air conditioning|Une piste de ski en plein désert, climatisée
6 8|An opening ceremony of nine days, for one badminton match|Une cérémonie d’ouverture de neuf jours, pour un match de badminton
6 13|The entire team paid in shares of a kebab shop|Toute l’équipe payée en actions d’un kebab
7 10|A rocket for Mars, found in a barn, full of hay|Une fusée pour Mars, retrouvée dans une grange, pleine de foin
7 14|The weather forecasts sold to the umbrella makers|Les prévisions météo vendues aux fabricants de parapluies
7 3|A cure for baldness tested on a village, now green|Un remède contre la calvitie testé sur un village entier, devenu vert
7 5|An earthquake caused by a machine to peel potatoes|Un tremblement de terre causé par une machine à éplucher les patates
7 2|Two hundred scientists paid to prove that they are tall|Deux cents scientifiques payés pour prouver sa grande taille
7 12|A Nobel Prize in their suitcase, in the name of somebody else|Un prix Nobel dans sa valise, au nom d’une autre personne
7 9|A tunnel to Australia, stopped under the bank|Un tunnel vers l’Australie, qui s’arrête sous la banque
7 13|A giant chicken escaped from the laboratory, and registered to vote|Un poulet géant échappé du laboratoire, et inscrit pour voter
7 4|A “death ray”: a pocket torch, paid at full price|Un « rayon de la mort » : une lampe de poche, payée au prix fort
7 0|A clone to go to the meetings: it resigned|Un clone pour aller aux réunions : il a démissionné
8 10|An empty museum, insured for a fortune|Un musée vide, assuré à prix d’or
8 11|The city’s cathedral, exchanged for a cruise|La cathédrale échangée contre une croisière
8 12|The crown jewels replaced by sweets|Les bijoux de la couronne remplacés par des bonbons
8 14|Atlantis found in the municipal pool, made of plaster|L’Atlantide découverte dans la piscine municipale, en plâtre
8 2|All the books of the city replaced by theirs|Tous les livres de la ville remplacés par le sien
8 0|Two thousand extras paid for ten years to applaud|Deux mille figurants payés dix ans pour applaudir
8 15|A theatre insured, then burnt for a better final scene|Un théâtre bien assuré, puis brûlé pour réussir la scène finale
8 9|The opera house sold to become a car wash|L’opéra vendu pour devenir une station de lavage
8 13|A genuine Leonardo, painted with ketchup|Un authentique Léonard de Vinci, peint au ketchup
8 4|A stolen masterpiece, used as a dartboard|Un chef-d’œuvre volé, utilisé comme jeu de fléchettes
9 10|A bridge that stops in the middle, paid to the other side|Un pont qui s’arrête au milieu, payé jusqu’au bout
9 11|The city bridge sold to tourists, twice|Le pont de la ville vendu à des touristes, deux fois
9 12|Speed cameras that send the money to their birthday fund|Des radars qui envoient l’argent dans sa cagnotte d’anniversaire
9 5|A tyre factory of their own, and nails on every road|Une usine de pneus dans la famille, et des clous sur toutes les routes
9 4|A train lost since 2014, and nobody dared to say so|Un train perdu depuis 2014, et personne n’a osé le dire
9 13|An airport with no planes, and an excellent buffet|Un aéroport sans avions, mais avec un excellent buffet
9 1|A motorway planned through the living room of the opposition|Une autoroute tracée à travers le salon de l’opposition
9 14|Self-driving buses, driven by a teenager with a joystick|Des bus « autonomes », conduits par un ado à la manette
9 0|A station closed for ten years, with 80 employees and announcements|Une gare fermée depuis dix ans, avec 80 employés et des annonces
9 6|A canal dug for their regatta, in place of the high street|Un canal creusé pour sa régate, à la place de la grande rue
10 3|Gold bars in the freezer, under the peas|Des lingots d’or au congélateur, sous les petits pois
10 12|The secret funds of the party, in the piggy bank of a nephew|La caisse noire du parti, dans la tirelire d’un neveu
10 4|Fake banknotes, with their own smile on them|De faux billets, avec son sourire dessus
10 0|A company in 41 countries, that sells nothing, but very well|Une société présente dans 41 pays, qui ne vend rien, mais très bien
10 14|The whole budget lost because of a comma|Tout le budget de la ville perdu à cause d’une virgule
10 11|The whole city registered in a tax haven, fountain included|La ville entière domiciliée dans un paradis fiscal, fontaine comprise
10 8|The treasury emptied for a collection of singing trout|Le Trésor public vidé pour une collection de truites chantantes
10 13|A cheese cellar worth more than the hospital|Une cave à fromages qui vaut plus cher que l’hôpital
10 2|The city’s accounts kept by a child of eight, who talked|Les comptes de la ville tenus par un enfant de huit ans, qui a tout dit
10 9|A lorry of cash, “lost” on a straight road|Un camion de billets « perdu » sur une route toute droite
11 8|State secrets exchanged for a ski pass|Des secrets d’État échangés contre un forfait de ski
11 12|A judge on their yacht, six summers in a row|Un juge sur son yacht, six étés de suite
11 5|The beach privatised, wave by wave|La plage privatisée, vague par vague
11 10|An island bought with public money, then lost at high tide|Une île achetée avec l’argent public, qui disparaît à marée haute
11 4|International smuggling of garden gnomes, through the airport|Un trafic international de nains de jardin, à l’aéroport
11 9|A cruise ship parked in the main square, without explanation|Un paquebot garé sur la grande place, sans explication
11 3|A thermal spa supplied with dishwater|Une station thermale alimentée par l’eau de vaisselle
11 1|A luxury hotel in the town hall, with offices as royal suites|Un hôtel de luxe ouvert dans la mairie, avec les bureaux en suites royales
11 14|An imaginary country, with 3,000 visas sold|Un pays imaginaire, et 3 000 visas vendus pour y aller
11 6|A safari in the city park, with dogs painted as zebras|Un safari dans le parc municipal, avec des chiens peints en zèbres
12 15|The 1995 election, where the dead voted, some of them twice|L’élection de 1995, où les morts ont voté, certains deux fois
12 10|The 1983 campaign, paid by a lottery without a winner|La campagne de 1983 payée par une loterie sans gagnant
12 14|Ballot boxes with a second bottom, and even a third|Des urnes à double fond, et même à triple fond
12 4|The police chief in their address book, as “Teddy bear”|Le numéro du chef de la police, enregistré sous le nom de « Nounours »
12 0|A court made of their cousins, one wig for twelve|Un tribunal composé de ses cousins, avec une seule perruque pour douze
12 9|Evidence thrown in the sea, then brought back by a dog|Des preuves jetées à la mer, puis rapportées par un chien
12 8|Their trial played by actors, with a prize at a festival|Son procès joué par des comédiens, et primé dans un festival
12 13|Thirty years of lawyers paid in truffles|Trente ans d’honoraires d’avocat payés en truffes
12 2|A law written by themselves, for themselves, with their first name|Une loi écrite de sa main, à son avantage, et qui porte son prénom
12 5|The city fountain, found in their garden, still running|La fontaine de la ville retrouvée dans son jardin, encore en marche
13 10|The fund against hunger, spent in one dinner|Le fonds contre la faim, dépensé en un seul dîner
13 3|Wine for the region, made without grapes|Le grand vin de la région, fait sans un seul raisin
13 5|A herd of 6,000 cows with subsidies, made of plywood|Un troupeau de 6 000 vaches subventionnées, en contreplaqué
13 11|The world cheese fair, with a single cheese, plastic|Le Salon mondial du fromage, avec un seul fromage, en plastique
13 7|Soup that glows in the dark, in all the canteens|Une soupe qui brille dans le noir, dans toutes les cantines
13 9|The “village bread”, delivered each morning from another continent|Le « pain du village », livré chaque matin d’un autre continent
13 12|The cartel of croissants, led by “the Godfather”|Le cartel des croissants, dirigé par « le Parrain »
13 4|The strategic reserve of chocolate: 80 tonnes, all eaten|La réserve stratégique de chocolat : 80 tonnes, toutes mangées
13 0|A horse entered for a race, found in the lasagne|Un cheval inscrit au tiercé, retrouvé dans les lasagnes
13 14|The restaurant guide, written by the owner of the first eleven|Le guide des restaurants, écrit par le propriétaire des onze premiers
14 12|The voters’ list sold to a dating site|La liste des électeurs vendue à un site de rencontres
14 4|Voting machines connected to their phone|Des machines à voter branchées sur son téléphone
14 10|The town’s data exchanged for a coffee machine|Les données de toute la ville échangées contre une machine à café
14 7|A robot in their place since 2019, and more popular|Un robot à sa place depuis 2019, et plus populaire
14 8|A press agency in the cellar: everything false, everything about them|Une agence de presse à la cave : tout est faux, et tout est à sa gloire
14 3|All medical secrets, read aloud by a voice assistant|Tous les secrets médicaux lus à voix haute par une enceinte connectée
14 0|Twenty thousand supporters online: one person, very tired|Vingt mille soutiens en ligne : une seule personne, très fatiguée
14 2|Exam results decided by a slot machine|Les résultats du bac décidés par une machine à sous
14 9|All the red lights of the city, run like a disco|Tous les feux rouges de la ville pilotés comme ceux d’une discothèque
14 5|A data centre cooled with the drinking water, warm since then|Un centre de données refroidi à l’eau potable : depuis, elle est tiède
15 6|The pension fund lost at the horse races|La caisse de retraite perdue aux courses de chevaux
15 12|Three thousand pensions paid to people born in 1790|Trois mille retraites versées à des gens nés en 1790
15 1|A retirement village sold at the foot of a volcano|Un village de retraités vendu au pied d’un volcan
15 10|The savings of the grannies, in a yacht called “Thank you Granny”|Les économies des mamies, dans un yacht nommé « Merci Mamie »
15 0|The retirement age decided by throwing darts|L’âge de la retraite décidé aux fléchettes
15 11|Four hundred elderly people on a cruise, on a ship tied to the quay|Quatre cents aînés envoyés en croisière, sur un bateau à quai
15 14|A bank for the elderly, whose code was “granny”|Une banque pour les aînés, dont le code secret était « mamie »
15 9|Free bus passes for the elderly, valid on the Moon|Des cartes de bus gratuites pour les aînés, valables sur la Lune
15 8|A museum of old age, with real pensioners in the window|Un musée du troisième âge, avec de vrais retraités en vitrine
15 13|The Christmas parcels of the elderly, sold at the market|Les colis de Noël des aînés, revendus au marché
`.trim().split('\n').map(l => l.split('|'));

// Each bribe of the campaign also has its own name, to remember it.
const SCHEMES = {};
`
deal|Scooters nobody ever saw|Des trottinettes que personne n’a jamais vues
deal|A car park without cars|Un parking sans voitures
deal|Golden paper clips|Des trombones en or
deal|Invisible Christmas lights|Des guirlandes de Noël invisibles
deal|A consultant who does not exist|Un consultant qui n’existe pas
deal|Very expensive sand|Du sable hors de prix
deal|Forty umbrellas for the desert|Quarante parapluies pour le désert
deal|A snow plough for the beach|Un chasse-neige pour la plage
deal|The statue that arrived without its head|La statue livrée sans la tête
deal|Left shoes only, in bulk|Un lot de chaussures, toutes du pied gauche
deal|A very tired racehorse|Un cheval de course très fatigué
deal|Three tons of confetti, already used|Trois tonnes de confettis déjà lancés
deal|A coffee machine for the price of a flat|Une machine à café au prix d’un appartement
deal|A yacht registered as a pedalo|Un yacht déclaré comme pédalo
deal|A company whose office is a letter box|Une société dont le siège est une boîte aux lettres
deal|Bottled air from the mountains|De l’air des montagnes en bouteille
deal|Second-hand fireworks|Des feux d’artifice d’occasion
deal|The lottery won three times in a row|Le loto gagné trois fois de suite
deal|A diamond found in a kebab|Un diamant trouvé dans un kebab
deal|The invoice written on a napkin|La facture écrite sur une serviette en papier
favor|A lift in a building without floors|Un ascenseur dans un immeuble sans étage
favor|Windows that open onto a wall|Des fenêtres qui donnent sur un mur
favor|Concrete that was mostly sand|Du béton fait surtout de sable
favor|A permit signed by the mayor’s dog|Un permis signé par le chien du maire
favor|A crane lent by the brother-in-law|Une grue prêtée par le beau-frère
favor|A car park with a single space, already reserved|Un parking d’une seule place, déjà réservée
favor|The staircase that stops halfway|L’escalier qui s’arrête à mi-chemin
favor|A balcony with no door|Un balcon sans porte
favor|The tower that leans, but only a little|La tour qui penche, mais juste un peu
favor|Walls made of painted cardboard|Des murs en carton peint
favor|The swimming pool in the foundations|La piscine cachée dans les fondations
favor|A roof sold as an option|Un toit vendu en option
favor|Plans drawn on a pizza box|Des plans dessinés sur une boîte à pizza
favor|The architect was a plumber|L’architecte était plombier
favor|A safety report written before the building|Un rapport de sécurité écrit avant l’immeuble
favor|Doors for people under one metre|Des portes pour les moins d’un mètre
favor|The site manager on a permanent siesta|Le chef de chantier en sieste permanente
favor|A lawn painted over a rubbish dump|Une pelouse peinte sur une décharge
favor|Bricks borrowed from the school|Des briques empruntées à l’école
favor|The friend’s villa, built with what was left|La villa du copain, bâtie avec les restes
kickback|Benches paid as thrones|Des bancs payés comme des trônes
kickback|A tunnel that goes nowhere|Un tunnel qui ne mène nulle part
kickback|The same road repaired five times|La même rue refaite cinq fois
kickback|A fountain without water|Une fontaine sans eau
kickback|Streetlights that light the factory|Des lampadaires qui éclairent l’usine
kickback|Plastic trees, watered every day|Des arbres en plastique, arrosés chaque jour
kickback|A roundabout with a single exit|Un rond-point avec une seule sortie
kickback|The bridge over the car park|Le pont au-dessus du parking
kickback|Traffic lights that are always red|Des feux de circulation toujours au rouge
kickback|A contract won by the only candidate|Un marché gagné par l’unique candidat
kickback|Ten thousand pens that do not write|Dix mille stylos qui n’écrivent pas
kickback|A study on the study of studies|Une étude sur l’étude des études
kickback|The bicycle path through the lake|La piste cyclable qui traverse le lac
kickback|Official flags with a spelling mistake|Des drapeaux officiels avec une faute d’orthographe
kickback|Giraffe feeders in the park|Des mangeoires à girafes dans le parc
kickback|The golden bin of the main square|La poubelle dorée de la grand-place
kickback|A canteen that serves only caviar|Une cantine qui ne sert que du caviar
kickback|A logo that cost as much as a school|Un logo au prix d’une école
kickback|The software that adds up wrong|Le logiciel qui se trompe dans les additions
kickback|A clock tower that is always at noon|Une horloge toujours à midi
bribe|An envelope in a cake|Une enveloppe dans un gâteau
bribe|A watch forgotten on purpose|Une montre oubliée exprès
bribe|A lifetime of cheese|Du fromage à vie
bribe|A very lucky tombola|Une tombola très chanceuse
bribe|A suitcase left at the station|Une valise laissée à la gare
bribe|A painting signed by nobody|Un tableau signé par personne
bribe|A cruise for the editor’s cat|Une croisière pour le chat de la rédaction
bribe|Sausages stuffed with banknotes|Des saucisses fourrées aux billets
bribe|A very well paid crossword|Une grille de mots croisés très bien payée
bribe|The tip of the century|Le pourboire du siècle
bribe|A piano, delivered at night|Un piano livré en pleine nuit
bribe|A loyalty card for silence|Une carte de fidélité pour se taire
bribe|Bank notes between the pages of a cookbook|Des billets entre les pages d’un livre de cuisine
bribe|An all-inclusive holiday for the witness|Des vacances tout compris pour le témoin
bribe|A ham with a double bottom|Un jambon à double fond
bribe|Chocolates that weigh two kilos each|Des chocolats de deux kilos pièce
bribe|A cheque in the name of Santa Claus|Un chèque au nom du père Noël
bribe|A massage chair for the whole newsroom|Un fauteuil massant pour toute la rédaction
bribe|The birthday present, eight months early|Le cadeau d’anniversaire, huit mois trop tôt
bribe|A teddy bear that rustles|Un ours en peluche qui fait un bruit de billets
lie|“It was my twin”|« C’était mon jumeau »
lie|“The dog ate the file”|« Le chien a mangé le dossier »
lie|“My account was hacked”|« Mon compte a été piraté »
lie|“I was at the dentist”|« J’étais chez le dentiste »
lie|“Those are not my shoes”|« Ces chaussures ne sont pas à moi »
lie|“It was a joke”|« C’était de l’humour »
lie|“I thought it was my own money”|« Je croyais que c’était mon argent »
lie|“I do not know this person”, said in their pool|« Je ne connais pas cette personne », dit dans sa piscine
lie|“The photo was taken from the wrong side”|« La photo est prise du mauvais côté »
lie|“I was sleepwalking”|« Je faisais une crise de somnambulisme »
lie|“It is a family tradition”|« C’est une tradition familiale »
lie|“The suitcase was already there”|« La valise était déjà là »
lie|“I never read what I sign”|« Je ne lis jamais ce que je signe »
lie|“It was for charity”, address unknown|« C’était pour une bonne œuvre », adresse inconnue
lie|“My phone wrote that by itself”|« Mon téléphone a écrit ça tout seul »
lie|“I was not born yet”|« C’était avant ma naissance »
lie|“It was a very big loan from my mother”|« C’est un très gros prêt de ma mère »
lie|“That is my accountant’s handwriting”|« C’est l’écriture de mon comptable »
lie|“I thought it was a costume party”|« Je croyais que c’était une soirée déguisée »
lie|“A goat did it”|« C’est la faute d’une chèvre »
propaganda|A crowd made of extras|Une foule de figurants
propaganda|A photo with too many hands|Une photo avec trop de mains
propaganda|Ten thousand robots in love|Dix mille robots amoureux
propaganda|A fake grandmother in tears|Une fausse grand-mère en larmes
propaganda|A survey of the family, at Sunday lunch|Un sondage en famille, au repas du dimanche
propaganda|A rainbow added by computer|Un arc-en-ciel ajouté par ordinateur
propaganda|The baby kissed forty times for the camera|Le bébé embrassé quarante fois pour la caméra
propaganda|A cured patient who was never ill|Un malade guéri qui n’a jamais été malade
propaganda|An interview with a mirror|Une interview face au miroir
propaganda|Applause recorded at a football match|Des applaudissements enregistrés au stade
propaganda|The song with the same name 112 times|La chanson qui répète le même nom 112 fois
propaganda|A nature documentary filmed in the living room|Un documentaire animalier tourné au salon
propaganda|A prize with one jury member: the winner|Un prix avec un seul juré : le gagnant
propaganda|Free balloons with a very big smile|Des ballons gratuits au très grand sourire
propaganda|The parrot who recites the programme|Le perroquet qui récite le programme
propaganda|A rescue at sea, in the bath|Un sauvetage en mer, tourné dans la baignoire
propaganda|A horoscope that says who to vote for|Un horoscope qui dit pour qui voter
propaganda|The kitten hired for the poster|Le chaton embauché pour l’affiche
propaganda|A quote by Einstein about the campaign|Une citation d’Einstein sur la campagne
propaganda|The victory parade, before the vote|Le défilé de la victoire, avant le vote
foreign|A very friendly ambassador|Un ambassadeur très amical
foreign|A parcel without a stamp|Un colis sans timbre
foreign|A phone that only calls abroad|Un téléphone qui n’appelle que l’étranger
foreign|A troll farm on holiday|Une usine à trolls en vacances
foreign|A crate marked “caviar”|Une caisse marquée « caviar »
foreign|A choir of spies|Une chorale d’espions
foreign|A submarine in the marina|Un sous-marin au port de plaisance
foreign|Twelve tourists with the same moustache|Douze touristes avec la même moustache
foreign|A nesting doll with a cheque inside|Une poupée gigogne avec un chèque dedans
foreign|The cultural exchange with no culture|L’échange culturel sans culture
foreign|A satellite above the bakery|Un satellite au-dessus de la boulangerie
foreign|The translator who never translates|L’interprète qui ne traduit jamais
foreign|A pigeon with a diplomatic passport|Un pigeon avec un passeport diplomatique
foreign|A bank on an island of forty people|Une banque sur une île de quarante habitants
foreign|Ice skates sent by a hot country|Des patins à glace offerts par un pays chaud
foreign|A generous prince, by e-mail|Un prince très généreux, par e-mail
foreign|The folk dancers with earpieces|Les danseurs folkloriques à oreillette
foreign|A chess club that never plays|Un club d’échecs qui ne joue jamais
foreign|Oil in the town fountain|Du pétrole dans la fontaine
foreign|A fishing boat with thirty antennas|Un bateau de pêche avec trente antennes
slander|A rumour whispered through a megaphone|Une rumeur chuchotée au mégaphone
slander|A witness who was on holiday|Un témoin qui était en vacances
slander|“My cousin’s hairdresser saw everything”|« Le coiffeur de ma cousine a tout vu »
slander|A complaint written on a napkin|Une plainte écrite sur une serviette
slander|A secret told to a parrot|Un secret confié à un perroquet
slander|A photo of somebody else’s back|La photo de dos de quelqu’un d’autre
slander|“I have proof, but at home”|« J’ai des preuves, mais chez moi »
slander|An accusation copied from a TV series|Une accusation copiée d’une série télé
trick|An anonymous letter, signed out of habit|Une lettre anonyme, signée par habitude
trick|A borrowed moustache|Une moustache empruntée
trick|A meeting in the car park, level −3|Un rendez-vous au parking, niveau −3
trick|A photo montage made on a Sunday|Un montage photo fait un dimanche
trick|A phone call with a funny voice|Un appel avec une drôle de voix
trick|A file found in a bin|Un dossier trouvé dans une poubelle
trick|The microphone in the flowerpot|Le micro dans le pot de fleurs
trick|A pizza delivered to the archives|Une pizza livrée aux archives
trick|The dog walker who takes notes|Le promeneur de chiens qui prend des notes
trick|A witness paid by the word|Un témoin payé au mot
trick|A key made of soap|Une clé moulée dans du savon
trick|A fake plumber at the courthouse|Un faux plombier au tribunal
trick|A wig left at the scene|Une perruque oubliée sur place
trick|Sunglasses at midnight|Des lunettes de soleil à minuit
trick|A stamp carved in a potato|Un tampon taillé dans une patate
trick|The confession written in advance|Des aveux écrits à l’avance
trick|A parrot trained to accuse|Un perroquet dressé pour accuser
trick|The evidence bought at a toy shop|Des preuves achetées au magasin de jouets
trick|The van marked “not the police”|La camionnette marquée « pas la police »
trick|A file photocopied with a thumb on it|Un dossier photocopié avec un pouce dessus
visit|A handshake with something inside|Une poignée de main bien garnie
visit|The briefcase that stayed behind|La mallette restée sur la chaise
visit|A lunch that lasted until Tuesday|Un déjeuner qui a duré jusqu’à mardi
visit|The visitor nobody wrote down|Le visiteur que personne n’a noté
visit|An orchid with an envelope|Une orchidée avec une enveloppe
visit|A favour “between friends”|Un service « entre amis »
visit|The box of cigars with no cigars|La boîte de cigares sans cigares
visit|A gift too heavy for the lift|Un cadeau trop lourd pour l’ascenseur
visit|A golf lesson at 3 a.m.|Une leçon de golf à 3 heures du matin
visit|The business card worth a fortune|La carte de visite qui vaut une fortune
visit|A coffee with ten thousand sugars|Un café avec dix mille sucres
visit|The hat that was not empty|Le chapeau qui n’était pas vide
visit|A donation from an extinct family|Un don d’une famille disparue
visit|The curtain that coughed|Le rideau qui toussait
visit|A book with no pages, only notes|Un livre sans pages, rien que des billets
visit|The helicopter on the town hall|L’hélicoptère sur la mairie
visit|A very generous parking meter|Un parcmètre très généreux
visit|The secret door behind the bookcase|La porte dérobée derrière la bibliothèque
visit|A fur coat in July|Un manteau de fourrure en juillet
visit|“You never saw me”|« Vous ne m’avez jamais vu »
`.trim().split('\n').map(l => l.split('|')).forEach(([k, en, fr]) => (SCHEMES[k] ??= []).push([en, fr]));
