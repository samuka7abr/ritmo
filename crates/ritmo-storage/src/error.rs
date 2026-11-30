//! Erros da camada de persistência.

use chrono::NaiveDate;

/// Erro de abertura, migration ou seed do banco.
#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    /// Erro devolvido pelo SQLite.
    #[error("erro do SQLite: {0}")]
    Sqlite(#[from] rusqlite::Error),

    /// Falha ao aplicar as migrations (a transação foi desfeita).
    #[error("falha ao aplicar as migrations: {0}")]
    Migration(#[from] rusqlite_migration::Error),

    /// Banco de uma versão mais nova que a deste app (por exemplo, backup importado
    /// de uma versão futura). O arquivo não é alterado.
    #[error("o banco tem esquema v{found}, mais novo que o v{supported} suportado por este app")]
    SchemaTooNew {
        /// `PRAGMA user_version` encontrado no arquivo.
        found: u32,
        /// Versão mais alta que este app conhece.
        supported: u32,
    },

    /// `PRAGMA user_version` negativo: o campo foi alterado por outro programa.
    #[error("PRAGMA user_version inválido no banco: {0}")]
    InvalidUserVersion(i64),

    /// O SQLite não manteve `foreign_keys = ON` (sem isso o cascade não funciona).
    #[error("o SQLite não ativou foreign_keys")]
    ForeignKeysUnavailable,

    /// O SQLite não entrou em modo WAL.
    #[error("o SQLite não ativou o modo WAL (modo atual: {0})")]
    WalUnavailable(String),

    /// O seed só carrega em banco recém-migrado.
    #[error("o seed exige um banco sem hábitos; recrie o banco antes de carregá-lo")]
    SeedRequiresEmptyDatabase,

    /// O seed só aceita um "hoje" que mantenha os dias da semana da data de referência.
    #[error("hoje ({today}) deve diferir de {reference} por um múltiplo de 7 dias")]
    SeedDateNotAligned {
        /// Data recebida.
        today: NaiveDate,
        /// Data de referência do seed.
        reference: NaiveDate,
    },

    /// Dado do seed inválido ou gerador sem solução.
    #[error("falha ao gerar o seed: {0}")]
    Seed(String),
}
