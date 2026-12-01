//! Porta `TemplateRepo`: tabela `template`.
//!
//! O `payload` é JSON no banco, mas a porta fala em `TemplateSnapshot` do
//! domínio: serializar e ler é da implementação (formato PROVISÓRIO,
//! banco.md, pendência 8; versão em `TemplateSnapshot::version`).

use chrono::NaiveDateTime;
use ritmo_domain::ids::TemplateId;
use ritmo_domain::lifecycle::TemplateSnapshot;

use crate::error::AppResult;

#[derive(Debug, Clone, PartialEq)]
pub struct Template {
    pub id: TemplateId,
    pub name: String,
    pub description: Option<String>,
    pub snapshot: TemplateSnapshot,
    pub builtin: bool,
    pub created_at: NaiveDateTime,
}

/// Template do usuário (`builtin = 0`). Os embutidos entram por migration.
#[derive(Debug, Clone, PartialEq)]
pub struct NewTemplate {
    pub name: String,
    pub description: Option<String>,
    pub snapshot: TemplateSnapshot,
}

pub trait TemplateRepo {
    /// Por `id`.
    fn templates(&self) -> AppResult<Vec<Template>>;

    fn template(&self, id: TemplateId) -> AppResult<Option<Template>>;

    fn add_template(
        &self,
        template: &NewTemplate,
        created_at: NaiveDateTime,
    ) -> AppResult<TemplateId>;

    /// `false` se não existia. Não decide sobre `builtin` (regra da aplicação).
    fn delete_template(&self, id: TemplateId) -> AppResult<bool>;
}
