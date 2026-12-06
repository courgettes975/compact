use thiserror::Error;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Error)]
pub enum Error {
    #[error("erreur d'E/S : {0}")]
    Io(#[from] std::io::Error),
    #[error("chemin d'entrée dangereux ({reason}) : {path:?}")]
    UnsafePath { path: String, reason: &'static str },
    #[error("limite dépassée : {0}")]
    LimitExceeded(&'static str),
    #[error("archive : {0}")]
    Archive(String),
    #[error("mot de passe requis")]
    PasswordRequired,
    #[error("mot de passe incorrect (ou données chiffrées corrompues)")]
    WrongPassword,
    #[error("opération annulée")]
    Cancelled,
    #[error("format non reconnu")]
    UnknownFormat,
}


