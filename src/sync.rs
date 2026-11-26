//! A mod's state behind a mutex, read even after a panic elsewhere poisoned it (the state is
//! plain data the mod keeps consistent itself).
use std::sync::{Mutex, MutexGuard};

/// The lock on `m`, poisoned or not.
pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_poisoned_lock_still_reads() {
        let m = std::sync::Arc::new(std::sync::Mutex::new(5));
        let poisoner = m.clone();
        let _ = std::thread::spawn(move || {
            let _guard = poisoner.lock().unwrap();
            panic!("poison");
        })
        .join();
        assert!(m.is_poisoned());
        assert_eq!(*super::lock(&m), 5);
    }
}
