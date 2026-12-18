### Serveur de stockage de fichier Rust End-to-End Post-Quantic Encryption Zero Knwonledge Zero metadata



Template de serveur de fichier simple HTTP : https://github.com/wiresock/simple-file-server


## Features à ajouter : 

- Connection HTTPS TLS 1.3 post quantique 

- Signature du certificat post quantique

- Le serveur possède un espace de stockage et une base de donnée

- L'espace de stockage est un dossier contenant uniquement des fichier chiffrés
    Si au moment du démarrage un fichier n'est pas chiffré il est automatiquement supprimé

- Authentification : 
    Le serveur n'accepte aucune requete d'un client qui n'est pas authentifié
    Utiliser authentification par token sécurisé post quantique
    Login et register 
        user_uid : le serveur en génère un au hasard qui n'existe pas déjà dans la base de donnée
        password : convention de sécurité des mot de passe
        A2F classique : compatible avec nimporte quelle appli d'auth, obligatoire
        Phrase de récupération de mot de passe : obligatoire 

- La base de données utilisateur contient uniquement :
    (hash user id, hash password + sel, hash phrase de recup)
    Le fichier de base de donnée est chiffré et binaire 
    Le serveur a besoin d'un mot de passe + clé de chiffrement + une clé USB identifiée pour déverouiller le fichier
        Si la clé USB est débranchée => le serveur arrete imédiatement d'avoir accès à la base de données user
        Il existe une liste de clée USB autorisée(au cas où une des clée USB est perdue ou défectueuse)
        stockée dans une base de donnée chiffrée et binaire qui nécessite un autre mot de passe

            Sur machine dédiée, possibilité d'activer un mode isolation :
                Tant que le serveur tourne : SSH et tout ce qui permet d'accéder à la machine à distance sont bloqués
                Tous les ports qui ne sont pas utiles aux fonctions du serveur sont bloqués
                Tous les services et processus qui ne sont pas utiles aux fonctions du serveur sont bloqués
    Utiliser Argon2id ou plus solide pour le hash

- Le serveur accepte les requetes : GET, POST, DELETE

- Requetes GET : 
    Demander à voir les fichiers et dossiers stocké
    Demander à télécharger un fichier
    Demander à télécharger un dossier sous forme d'archive compressée avec mot de passe obligatoire

- Requetes POST : 
    Demander à upload un fichier
    Le serveur vérifie si le fichier est chiffré avant de l'accepter
    Si le fichier est chiffré il vérifie le type de chiffrement utilisé 
        Certains chiffrement sont autorisé, d'autres non(trop faible) => liste de chiffrement autorisé

- Requetes DELETE : 
    Demander à supprimer un fichier ou un dossier







## Client 
# Tout ce procédé se fait en dehors du serveur
- Un client génère 1 clées publiques et une clée privée post quantique 
    Private_Key
    Public_Key signée + certificat
- Il se connecte au serveur avec user_id mot de passe et 2AF
- Utilisation du chiffrement hybride :
    Alice prend la clé publique de Bob
    Elle génère une clé symetrique
    Elle chiffre la clé symetrique avec la clée publique de Bob
    Elle chiffre un fichier avec la clé symétrique chiffrée
    Elle envoie le fichier sur le serveur 

    Bob télécharge le fichier
    Bob attend que Alice lui envoie la clée symétrique chiffré sur un canal externe 
    Bob déchiffre la clée
    Bob déchiffre le fichier avec la clée déchiffrée



### Liste des technologies à utiliser
1. Langage et environnement
    Rust : langage principal du serveur et des outils cryptographiques.
    Tokio : environnement asynchrone pour gérer les connexions réseau.
    Cargo : gestion des dépendances et compilation.
    Linux Debian Server : système d'exploitation de la machine dédiée.
    systemd : gestion des services et du démarrage du serveur.

2. Serveur réseau et API
    Axum : framework HTTP pour développer l'API REST.
    Tokio : gestion des connexions simultanées.
    Rustls : implémentation TLS en Rust.
    Hyper : couche HTTP utilisée avec Axum.
    TLS 1.3 : sécurisation des communications.
    OpenAPI / Swagger : documentation de l'API.
    Serde : sérialisation et désérialisation des données.

3. Cryptographie post-quantique
    ML-KEM-768 / ML-KEM-1024 (FIPS 203) : échange et encapsulation de clés post-quantiques.
    ML-DSA-65 / ML-DSA-87 (FIPS 204) : signatures numériques post-quantiques.
    SLH-DSA (FIPS 205) : algorithme alternatif de signature post-quantique.
    X25519 + ML-KEM-768 : échange hybride classique et post-quantique.
    AES-256-GCM : chiffrement authentifié des fichiers.
    ChaCha20-Poly1305 : alternative de chiffrement authentifié.
    HKDF-SHA-384 / HKDF-SHA-512 : dérivation de clés cryptographiques.
    SHA-384 / SHA-512 / SHA3-512 : fonctions de hachage.
    HMAC-SHA-512 : authentification cryptographique des données et tokens.
    RustCrypto : écosystème de bibliothèques cryptographiques Rust.
    aws-lc-rs : fournisseur cryptographique pour Rustls.

4. Chiffrement et gestion des clés côté client
    ML-KEM : protection de l'échange des clés symétriques.
    AES-256-GCM : chiffrement des fichiers.
    HKDF : dérivation des clés de chiffrement.
    rand / getrandom : génération de nombres aléatoires cryptographiquement sûrs.
    zeroize : effacement des données sensibles en mémoire.
    ML-DSA : signature des clés et des métadonnées.
    X.509 : format de certificats numériques.

5. Authentification et gestion des utilisateurs
    Argon2id : hachage sécurisé des mots de passe et des phrases de récupération.
    TOTP (RFC 6238) : authentification à deux facteurs compatible avec les applications classiques.
    HMAC-SHA-256 : protection et vérification des tokens d'authentification.
    getrandom : génération des identifiants utilisateurs et tokens aléatoires.
    zxcvbn : évaluation de la robustesse des mots de passe.
    UUID v4 : génération des identifiants utilisateurs aléatoires.

6. Base de données et stockage
    SQLite : base de données des utilisateurs et des métadonnées.
    SQLCipher : chiffrement de la base de données.
    rusqlite : interface Rust pour SQLite.
    Bincode : sérialisation binaire des structures de données.
    Serde : gestion des structures et des données.
    Filesystem Linux (ext4) : stockage des fichiers chiffrés.
    Zstandard (Zstd) : compression des données et des archives.
    ZIP AES-256 : création d'archives protégées par mot de passe, sans utiliser l'ancien chiffrement ZIP traditionnel.

7. Sécurité système et isolation
    nftables : filtrage du trafic réseau et des ports.
    AppArmor : restriction des permissions des processus.
    systemd sandboxing : limitation des accès des services.
    auditd : journalisation des événements de sécurité.
    udev : détection et surveillance des clés USB.
    LUKS2 : chiffrement des supports et volumes de stockage.
    Linux capabilities : limitation des privilèges système.
    OpenSSH : gestion de l'accès SSH, désactivé pendant le mode isolation.
    fail2ban : protection contre certaines tentatives répétées de connexion.

8. Tests, qualité et maintenance
    cargo test : tests unitaires et fonctionnels.
    cargo audit : détection des vulnérabilités connues dans les dépendances.
    cargo deny : contrôle des dépendances et licences.
    cargo clippy : analyse statique du code Rust.
    cargo fmt : formatage du code.
    Criterion.rs : tests de performances.
    OWASP ZAP : tests de sécurité de l'API.
    Fuzzing (cargo-fuzz) : recherche de comportements inattendus.
    Git : gestion des versions du projet.
    Docker : environnement de développement et de tests isolés.
