/// Limites appliquées à toute extraction (une archive est considérée hostile).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Limits {
    pub max_files: u64,
    pub max_total_bytes: u64,
    pub max_depth: usize,
    /// Rapport maximal taille décompressée / taille compressée.
    pub max_ratio: u64,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_files: 100_000,
            max_total_bytes: 64 * 1024 * 1024 * 1024,
            max_depth: 64,
            max_ratio: 1_000,
        }
    }
}

impl Limits {
    pub fn check_files(&self, n: u64) -> crate::Result<()> {
        if n > self.max_files {
            return Err(crate::Error::LimitExceeded("nombre de fichiers"));
        }
        Ok(())
    }

    pub fn check_total(&self, bytes: u64) -> crate::Result<()> {
        if bytes > self.max_total_bytes {
            return Err(crate::Error::LimitExceeded("taille totale"));
        }
        Ok(())
    }

    pub fn check_ratio(&self, compressed: u64, uncompressed: u64) -> crate::Result<()> {
        if compressed > 0 && uncompressed / compressed > self.max_ratio {
            return Err(crate::Error::LimitExceeded("rapport de compression"));
        }
        Ok(())
    }
}
