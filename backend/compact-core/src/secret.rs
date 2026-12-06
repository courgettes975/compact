//! Mot de passe en mémoire : effacé à la libération, jamais affiché (Debug masqué),
//! jamais sérialisé. À ne pas copier dans des messages d'erreur ni des journaux.

use zeroize::Zeroizing;

pub struct Secret(Zeroizing<String>);

impl Secret {
    pub fn new(s: impl Into<String>) -> Self {
        Secret(Zeroizing::new(s.into()))
    }
    /// Accès au texte : réservé aux appels de chiffrement/déchiffrement.
    pub fn expose(&self) -> &str {
        &self.0
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Secret(***)")
    }
}

/// Option de mot de passe : une chaîne vide équivaut à « aucun mot de passe ».
pub fn non_empty(pw: Option<&Secret>) -> Option<&Secret> {
    pw.filter(|p| !p.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn debug_never_shows_the_secret() {
        let s = Secret::new("Tr3s-Secret");
        assert!(!format!("{s:?}").contains("Secret#") && !format!("{s:?}").contains("Tr3s"));
        assert!(non_empty(Some(&Secret::new(""))).is_none());
    }
}
