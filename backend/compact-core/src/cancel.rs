//! Annulation coopérative (Phase 11 : trou SEC-009/013).
//!
//! Un `CancelToken` est posé sur le thread qui exécute l'opération (`scope`) ; les boucles de
//! copie et de parcours appellent `check()`. Aucun changement d'API des moteurs : le jeton est
//! porté par un `thread_local`. Granularité : un bloc de 64 Kio pour les copies, une entrée sinon.
//! Limite : un décodage interne d'une bibliothèque (ex. un seul énorme bloc LZMA2) ne peut pas
//! être interrompu avant la prochaine lecture/écriture de notre code.

use crate::error::{Error, Result};
use std::cell::RefCell;
use std::io::{self, Seek, SeekFrom, Write};
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct CancelToken(Arc<AtomicBool>, Arc<AtomicI64>);

impl Default for CancelToken {
    fn default() -> Self {
        Self(Arc::default(), Arc::new(AtomicI64::new(-1)))
    }
}

impl CancelToken {
    pub fn new() -> Self {
        Self::default()
    }
    /// Aide de test : le jeton s'annule tout seul au `n`-ième `check()` (annulation déterministe
    /// au milieu d'une opération, sans dépendre du temps).
    #[doc(hidden)]
    pub fn cancel_after_checks(n: i64) -> Self {
        let t = Self::default();
        t.1.store(n, Ordering::SeqCst);
        t
    }
    fn tick(&self) {
        let n = self.1.load(Ordering::SeqCst);
        if n >= 0 {
            if n == 0 {
                self.cancel();
            } else {
                self.1.store(n - 1, Ordering::SeqCst);
            }
        }
    }
    pub fn cancel(&self) {
        self.0.store(true, Ordering::SeqCst);
    }
    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

thread_local! {
    static CURRENT: RefCell<Option<CancelToken>> = const { RefCell::new(None) };
}

struct Restore(Option<CancelToken>);
impl Drop for Restore {
    fn drop(&mut self) {
        let prev = self.0.take();
        CURRENT.with(|c| *c.borrow_mut() = prev);
    }
}

/// Exécute `f` avec `token` actif sur ce thread (restauré ensuite, même en cas de panique).
pub fn scope<T>(token: &CancelToken, f: impl FnOnce() -> T) -> T {
    let prev = CURRENT.with(|c| c.borrow_mut().replace(token.clone()));
    let _g = Restore(prev);
    f()
}

/// Exécute `f` SANS jeton (ex. finaliser proprement un écrivain avant de supprimer sa sortie).
pub fn suspended<T>(f: impl FnOnce() -> T) -> T {
    let prev = CURRENT.with(|c| c.borrow_mut().take());
    let _g = Restore(prev);
    f()
}

/// `Err(Cancelled)` si l'opération courante a été annulée.
pub fn check() -> Result<()> {
    let hit = CURRENT.with(|c| {
        c.borrow().as_ref().is_some_and(|t| {
            t.tick();
            t.is_cancelled()
        })
    });
    if hit {
        Err(Error::Cancelled)
    } else {
        Ok(())
    }
}

/// Même test, sous forme d'erreur d'E/S (pour les `Write`/`Read` passés à des bibliothèques).
pub fn check_io() -> io::Result<()> {
    check().map_err(|_| io::Error::other("annulé"))
}

/// Écrivain qui refuse d'écrire après annulation (rend interruptibles les créations d'archives).
pub struct CancelWriter<W>(pub W);
impl<W: Write> Write for CancelWriter<W> {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        check_io()?;
        self.0.write(b)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.0.flush()
    }
}
impl<W: Seek> Seek for CancelWriter<W> {
    fn seek(&mut self, p: SeekFrom) -> io::Result<u64> {
        self.0.seek(p)
    }
}
impl<W: io::Read> io::Read for CancelWriter<W> {
    fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
        self.0.read(b)
    }
}

/// Si l'opération a été annulée, toute erreur (y compris celles que les bibliothèques fabriquent
/// à partir de notre erreur d'E/S « annulé ») devient `Error::Cancelled`.
pub fn map_io(e: Error) -> Error {
    if check().is_err() {
        Error::Cancelled
    } else {
        e
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_only_inside_scope_and_after_cancel() {
        assert!(check().is_ok());
        let t = CancelToken::new();
        scope(&t, || {
            assert!(check().is_ok());
            t.cancel();
            assert!(matches!(check(), Err(Error::Cancelled)));
        });
        assert!(check().is_ok(), "le jeton ne fuit pas hors du scope");
    }

    #[test]
    fn writer_stops_after_cancel() {
        let t = CancelToken::new();
        let mut w = CancelWriter(Vec::new());
        scope(&t, || {
            w.write_all(b"ab").unwrap();
            t.cancel();
            assert!(w.write_all(b"cd").is_err());
        });
        assert_eq!(w.0, b"ab");
    }
}
