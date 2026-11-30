//! Trava de `Mutex` que ignora envenenamento: os dados em memória continuam
//! consistentes porque cada operação termina antes de qualquer pânico possível.

use std::sync::{Mutex, MutexGuard, PoisonError};

pub(crate) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
