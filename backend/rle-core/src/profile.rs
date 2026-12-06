//! Profils de compression : un nom → format, niveau, options. Profils intégrés + profils
//! personnalisés (JSON). Aucun profil ne contourne la sécurité : le mot de passe d'un profil
//! « sécurisé » est exigé, jamais stocké dans le profil.

use crate::{Error, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    pub label: String,
    /// zip | 7z | tar | tar.gz | tar.xz
    pub format: String,
    /// Niveau 0-9 (None = défaut du moteur).
    pub level: Option<u8>,
    /// Ne pas recompresser les fichiers déjà compressés (ZIP seulement).
    #[serde(default)]
    pub smart: bool,
    /// Exige un mot de passe (AES-256, zip ou 7z).
    #[serde(default)]
    pub encrypt: bool,
}

fn p(name: &str, label: &str, format: &str, level: u8, smart: bool, encrypt: bool) -> Profile {
    Profile { name: name.into(), label: label.into(), format: format.into(), level: Some(level), smart, encrypt }
}

/// Les six profils du cahier des charges.
pub fn builtin() -> Vec<Profile> {
    vec![
        p("max", "Compression maximale", "7z", 9, false, false),
        p("fast", "Compression rapide", "tar.gz", 1, false, false),
        p("longterm", "Archivage longue durée", "tar.xz", 9, false, false),
        p("universal", "Partage universel", "zip", 6, true, false),
        p("secure", "Archive sécurisée", "7z", 6, false, true),
        p("quickbackup", "Sauvegarde rapide", "zip", 1, true, false),
    ]
}

impl Profile {
    /// Contrôle de cohérence (profil personnalisé venant d'un fichier = entrée non fiable).
    pub fn validate(&self) -> Result<()> {
        if !matches!(self.format.as_str(), "zip" | "7z" | "tar" | "tar.gz" | "tar.xz") {
            return Err(Error::Archive(format!("profil {} : format inconnu {}", self.name, self.format)));
        }
        if self.level.is_some_and(|l| l > 9) {
            return Err(Error::Archive(format!("profil {} : niveau hors 0-9", self.name)));
        }
        if self.encrypt && !matches!(self.format.as_str(), "zip" | "7z") {
            return Err(Error::Archive(format!("profil {} : le chiffrement exige zip ou 7z", self.name)));
        }
        if self.name.trim().is_empty() {
            return Err(Error::Archive("profil sans nom".into()));
        }
        Ok(())
    }
}

/// Profil intégré par nom.
pub fn by_name(name: &str) -> Result<Profile> {
    builtin().into_iter().find(|p| p.name == name).ok_or_else(|| Error::Archive(format!("profil inconnu : {name}")))
}

/// Profils personnalisés : un tableau JSON de `Profile`. Taille bornée (64 Kio).
pub fn load_custom(json: &str) -> Result<Vec<Profile>> {
    if json.len() > 64 * 1024 {
        return Err(Error::Archive("fichier de profils trop gros".into()));
    }
    let v: Vec<Profile> = serde_json::from_str(json).map_err(|e| Error::Archive(format!("profils invalides : {e}")))?;
    for p in &v {
        p.validate()?;
    }
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_profiles_are_valid_and_unique() {
        let b = builtin();
        assert_eq!(b.len(), 6);
        for p in &b {
            p.validate().unwrap();
        }
        let mut n: Vec<_> = b.iter().map(|p| p.name.clone()).collect();
        n.sort();
        n.dedup();
        assert_eq!(n.len(), 6);
    }

    #[test]
    fn custom_profile_validation() {
        let ok = r#"[{"name":"mien","label":"Mon profil","format":"zip","level":3,"smart":true}]"#;
        assert_eq!(load_custom(ok).unwrap()[0].level, Some(3));
        assert!(load_custom(r#"[{"name":"x","label":"x","format":"rar","level":1}]"#).is_err());
        assert!(load_custom(r#"[{"name":"x","label":"x","format":"zip","level":12}]"#).is_err());
        assert!(load_custom(r#"[{"name":"x","label":"x","format":"tar.gz","level":1,"encrypt":true}]"#).is_err());
        assert!(load_custom("pas du json").is_err());
        assert!(by_name("inconnu").is_err());
    }
}
