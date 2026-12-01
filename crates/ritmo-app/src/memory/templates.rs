//! `TemplateRepo` em memória.

use chrono::NaiveDateTime;
use ritmo_domain::ids::TemplateId;

use super::MemoryStore;
use crate::error::AppResult;
use crate::ports::templates::{NewTemplate, Template, TemplateRepo};

#[derive(Debug, Default)]
pub(super) struct TemplatesData {
    last_id: i64,
    templates: Vec<Template>,
}

impl TemplatesData {
    /// Apagar todos os dados: fica só o que é embutido (`builtin`).
    pub(super) fn remove_user_templates(&mut self) {
        self.templates.retain(|t| t.builtin);
    }
}

impl TemplateRepo for MemoryStore {
    fn templates(&self) -> AppResult<Vec<Template>> {
        Ok(self.data().templates.templates.clone())
    }

    fn template(&self, id: TemplateId) -> AppResult<Option<Template>> {
        Ok(self
            .data()
            .templates
            .templates
            .iter()
            .find(|t| t.id == id)
            .cloned())
    }

    fn add_template(
        &self,
        template: &NewTemplate,
        created_at: NaiveDateTime,
    ) -> AppResult<TemplateId> {
        let mut guard = self.data();
        let data = &mut guard.templates;
        data.last_id += 1;
        let id = TemplateId(data.last_id);
        data.templates.push(Template {
            id,
            name: template.name.clone(),
            description: template.description.clone(),
            snapshot: template.snapshot.clone(),
            builtin: false,
            created_at,
        });
        Ok(id)
    }

    fn delete_template(&self, id: TemplateId) -> AppResult<bool> {
        let mut guard = self.data();
        let templates = &mut guard.templates.templates;
        let before = templates.len();
        templates.retain(|t| t.id != id);
        Ok(templates.len() != before)
    }
}
