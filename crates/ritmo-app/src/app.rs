//! `App`: só agrupa as portas. Nenhum caso de uso mora aqui; eles são funções
//! livres em `usecases::*` que recebem `&App`.

use chrono::NaiveDate;

use crate::ports::{Clock, Platform, Store};

pub struct App {
    store: Box<dyn Store>,
    clock: Box<dyn Clock>,
    platform: Box<dyn Platform>,
}

impl App {
    pub fn new(store: Box<dyn Store>, clock: Box<dyn Clock>, platform: Box<dyn Platform>) -> Self {
        App {
            store,
            clock,
            platform,
        }
    }

    pub fn store(&self) -> &dyn Store {
        self.store.as_ref()
    }

    pub fn clock(&self) -> &dyn Clock {
        self.clock.as_ref()
    }

    pub fn platform(&self) -> &dyn Platform {
        self.platform.as_ref()
    }

    /// Hoje, no dia local do aparelho.
    pub fn today(&self) -> NaiveDate {
        self.clock.today()
    }
}
