
use actix_multipart::Multipart;
use std::ops::Deref;
use std::path::PathBuf;
use actix_web::{delete, get, post, web, App, HttpResponse, HttpServer, Responder};
use futures::{StreamExt, TryStreamExt};
use sanitize_filename::sanitize;
use tokio::{fs::File, io::{self, AsyncBufReadExt, AsyncWriteExt, BufReader}};
use std::fs;
use std::path::Path;
use tokio_util::io::ReaderStream;
use clap::{Command, arg};
use rustls::{ServerConfig, Certificate};
use rustls_pemfile::{certs, rsa_private_keys, pkcs8_private_keys, ec_private_keys};



/// Gère l'envoi de fichiers vers le serveur.
///
/// Cette fonction utilise le contenu de la requête Multipart pour traiter les fichiers envoyés.
/// Elle parcourt chaque partie de la requête jusqu'à ce qu'il n'y ait plus de données à lire.
///
/// Si une partie correspond à un fichier (déterminé par la présence d'un nom de fichier dans
/// les informations de disposition du contenu), la fonction nettoie ce nom afin d'éviter
/// les attaques de traversée de répertoires et autres problèmes de sécurité.
///
/// Elle vérifie ensuite si un fichier portant le même nom existe déjà sur le serveur.
///
/// Si le fichier n'existe pas, un nouveau fichier est créé et les données reçues y sont écrites.
/// Si le fichier existe déjà, la fonction renvoie une réponse Conflict et ne l'écrase pas.
///
/// # Arguments
///
/// * `payload` - Une référence mutable vers un contenu Multipart représentant les données
///   du fichier envoyé.
///
/// # Retour
///
/// Une réponse HTTP pouvant être :
/// * `Ok` avec un message de confirmation si le fichier a été envoyé avec succès.
/// * `BadRequest` si le nom du fichier est invalide ou vide.
/// * `Conflict` si un fichier portant le même nom existe déjà sur le serveur.
#[post("/upload")]
async fn upload(mut payload: Multipart) -> impl Responder {
    while let Ok(Some(mut field)) = payload.try_next().await {
        let content_disposition = field.content_disposition();
        let filename = sanitize(content_disposition.get_filename().unwrap_or_default());
        if filename.is_empty() {
            return HttpResponse::BadRequest().body("Invalid filename");
        }
        let filepath = format!("./{}", filename);
        if Path::new(&filepath).exists() {
            return HttpResponse::Conflict().body("File already exists");
        }
        let mut f = File::create(&filepath).await.unwrap();
        while let Some(chunk) = field.next().await {
            let data = chunk.unwrap();
            f.write_all(&data).await.unwrap();
        }
    }
    HttpResponse::Ok().body("File uploaded successfully")
}

/// Gère les demandes de téléchargement de fichiers sur le serveur.
///
/// La fonction vérifie si le fichier demandé existe. Si c'est le cas, elle renvoie
/// son contenu dans son intégralité.
///
/// Cette méthode peut être peu efficace pour les fichiers volumineux, car elle charge
/// l'ensemble du fichier en mémoire avant de l'envoyer.
///
/// # Arguments
///
/// * `filename` - Un `web::Path<String>` représentant le nom du fichier à télécharger.
///
/// # Retour
///
/// Une réponse HTTP pouvant être :
/// * `Ok` avec le contenu du fichier dans le corps de la réponse.
/// * `NotFound` si le fichier n'existe pas.
#[get("/download/{filename}")]
async fn download(filename: web::Path<String>) -> impl Responder {
    let filename = sanitize(filename.into_inner());
    let filepath = format!("./{}", filename);

    if Path::new(&filepath).exists() {
        let data = fs::read(filepath).unwrap();
        HttpResponse::Ok().body(data)
    } else {
        HttpResponse::NotFound().body("File not found")
    }
}

/// Gère les demandes de téléchargement de fichiers sur le serveur en envoyant
/// leur contenu par morceaux.
///
/// Cette méthode est plus efficace pour les fichiers volumineux, car elle transmet
/// les données progressivement au lieu de charger le fichier entier en mémoire.
///
/// # Arguments
///
/// * `path` - Un `web::Path<String>` représentant le chemin du fichier à télécharger.
///
/// # Retour
///
/// Une réponse HTTP pouvant être :
/// * `Ok` avec un flux contenant les données du fichier.
/// * `InternalServerError` si une erreur survient lors de la lecture du fichier.
/// * `NotFound` si le fichier n'existe pas.
#[get("/download-chunked/{filename:.*}")]
async fn chunked_download(path: web::Path<String>) -> impl Responder {
    let filename = sanitize(path.into_inner());
    let file_path = PathBuf::from("./").join(filename);

    if file_path.exists() {
        match File::open(&file_path).await {
            Ok(file) => HttpResponse::Ok().streaming(ReaderStream::new(file)),
            Err(_) => HttpResponse::InternalServerError().body("Could not read file"),
        }
    } else {
        HttpResponse::NotFound().body("File not found")
    }
}

/// Gère la suppression de fichiers sur le serveur.
///
/// Cette fonction nettoie le nom du fichier fourni et vérifie si celui-ci existe
/// sur le serveur.
///
/// Si le fichier existe, il est supprimé.
/// Dans le cas contraire, une réponse indiquant que le fichier est introuvable est renvoyée.
///
/// # Arguments
///
/// * `filename` - Un `web::Path<String>` représentant le nom du fichier à supprimer.
///
/// # Retour
///
/// Une réponse HTTP pouvant être :
/// * `Ok` avec un message de confirmation si le fichier a été supprimé avec succès.
/// * `NotFound` si le fichier n'existe pas.
#[delete("/{filename}")]
async fn delete(filename: web::Path<String>) -> impl Responder {
    let filename = sanitize(filename.into_inner());
    let filepath = format!("./{}", filename);

    if Path::new(&filepath).exists() {
        fs::remove_file(filepath).unwrap();
        HttpResponse::Ok().body("File deleted successfully")
    } else {
        HttpResponse::NotFound().body("File not found")
    }
}

/// Point d'entrée de l'application File Server.
///
/// Cette fonction configure les arguments de la ligne de commande, récupère les
/// paramètres fournis par l'utilisateur, configure le serveur HTTP et démarre
/// celui-ci jusqu'à son arrêt.
///
/// Arguments de la ligne de commande :
/// * `--port [PORT]` : port sur lequel écouter les connexions. Valeur par défaut : 3000.
/// * `--tls-cert [CERT]` : chemin vers le fichier contenant le certificat TLS. Facultatif.
/// * `--tls-key [KEY]` : chemin vers le fichier contenant la clé privée TLS. Facultatif.
///
/// Si les arguments `--tls-cert` et `--tls-key` sont tous les deux fournis,
/// le serveur utilise HTTPS. Sinon, il utilise HTTP.
///
/// Le serveur propose les services suivants :
/// * `upload` : permet d'envoyer un fichier sur le serveur.
/// * `download` : permet de télécharger un fichier.
/// * `chunked_download` : permet de télécharger un fichier par morceaux.
/// * `delete` : permet de supprimer un fichier.
///
/// Le serveur peut être arrêté en appuyant sur la touche ENTRÉE.
///
/// # Erreurs
///
/// Renvoie une erreur `std::io::Error` si un problème survient lors de la configuration
/// ou de l'exécution du serveur.
///
/// Cela inclut notamment les erreurs suivantes :
/// * Impossible d'ouvrir le port demandé.
/// * Impossible de lire le certificat TLS ou la clé privée.
/// * Impossible de configurer le serveur.
///
/// # Exemples
///
/// Démarrer le serveur sur le port 3000 sans TLS :
///
/// ```
/// cargo run -- --port 3000
/// ```
///
/// Démarrer le serveur sur le port 3000 avec TLS :
///
/// ```
/// cargo run -- --port 3000 --tls-cert cert.pem --tls-key key.pem
/// ```
#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Définition des arguments de la ligne de commande
    let matches = Command::new("File Server")
    .version("1.0")
    .author("Vadim Smirnov")
    .about("Serves files over HTTP/HTTPS")
    .arg(arg!(--port [PORT] "Port to listen on").default_value("3000"))
    .arg(arg!(--"tls-cert" [CERT] "Path to the TLS certificate file"))
    .arg(arg!(--"tls-key" [KEY] "Path to the TLS key file"))
    .get_matches();

    // Récupération du port fourni dans les arguments de la ligne de commande
    let port = matches.get_one::<String>("port").unwrap().as_str();
    let bind_address = format!("0.0.0.0:{}", port);

    // Création d'un canal à usage unique pour permettre l'arrêt du serveur
    let (tx, rx) = tokio::sync::oneshot::channel();

    // Lancement d'une tâche qui attend une ligne saisie dans l'entrée standard,
    // puis envoie un signal au canal pour demander l'arrêt du serveur
    tokio::spawn(async move {
        let mut reader = BufReader::new(io::stdin());
        let mut buffer = String::new();
        reader.read_line(&mut buffer).await.expect("Failed to read line from stdin");
        tx.send(()).unwrap();
    });

    // Création d'un nouveau serveur HTTP
    let server = HttpServer::new(|| {
        App::new()
            .service(upload)
            .service(download)
            .service(chunked_download)
            .service(delete)
    });

    // Association du serveur à l'adresse sans configuration TLS ==> HTTP
    println!("Listening on http://{}", bind_address);
    server.bind(bind_address)?


    // Démarrage du serveur
    let server = server.run();

    // Attente de la fin du serveur ou de la réception du signal d'arrêt
    tokio::select! {
        _ = server => {},
        _ = rx => {
            println!("ENTER pressed, shutting down");
        }
    }

    Ok(())
}
