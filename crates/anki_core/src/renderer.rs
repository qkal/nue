use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::domain::{CardTemplate, Note, NoteType};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenderedCard {
    pub question_html: String,
    pub answer_html: String,
    pub css: String,
    pub media_refs: Vec<String>,
}

pub struct TemplateRenderer;

impl TemplateRenderer {
    pub fn render(note: &Note, note_type: &NoteType, template: &CardTemplate) -> RenderedCard {
        let field_map: Vec<(&str, &str)> = note_type
            .fields
            .iter()
            .zip(note.field_values.iter())
            .map(|(f, v)| (f.name.as_str(), v.as_str()))
            .collect();

        let question = Self::render_template(&template.front, &field_map);
        let answer = Self::render_template(&template.back, &field_map);

        let media_refs = Self::extract_media_refs(&question, &answer);

        RenderedCard {
            question_html: question,
            answer_html: answer,
            css: note_type.css.clone(),
            media_refs,
        }
    }

    fn render_template(template: &str, fields: &[(&str, &str)]) -> String {
        let mut result = template.to_string();

        // Cloze filter: {{cloze:FieldName}} shows deletions on front
        let cloze_filter_re = Regex::new(r"\{\{cloze:([^}]+)\}\}").unwrap();
        result = cloze_filter_re
            .replace_all(&result, |caps: &regex::Captures| {
                let field_name = caps[1].trim();
                let value = fields
                    .iter()
                    .find(|(n, _)| *n == field_name)
                    .map(|(_, v)| *v)
                    .unwrap_or("");
                Self::render_cloze_field(value, true)
            })
            .into_owned();

        // Cloze deletions: {{c1::text}} or {{c1::text::hint}}
        let cloze_re = Regex::new(r"\{\{c(\d+)::([^}:]+)(?:::([^}]+))?\}\}").unwrap();
        result = cloze_re
            .replace_all(&result, |caps: &regex::Captures| {
                let text = &caps[2];
                let has_hint = caps.get(3).is_some();
                if has_hint {
                    format!("<span class=\"cloze\">[...]</span>")
                } else {
                    format!("<span class=\"cloze\">{text}</span>")
                }
            })
            .into_owned();

        // Field replacement: {{FieldName}}
        let field_re = Regex::new(r"\{\{([^#/][^}]*)\}\}").unwrap();
        result = field_re
            .replace_all(&result, |caps: &regex::Captures| {
                let name = caps[1].trim();
                fields
                    .iter()
                    .find(|(n, _)| *n == name)
                    .map(|(_, v)| v.to_string())
                    .unwrap_or_default()
            })
            .into_owned();

        result
    }

    fn render_cloze_field(value: &str, hide: bool) -> String {
        let cloze_re = Regex::new(r"\{\{c(\d+)::([^}:]+)(?:::([^}]+))?\}\}").unwrap();
        cloze_re
            .replace_all(value, |caps: &regex::Captures| {
                let text = &caps[2];
                if hide {
                    if caps.get(3).is_some() {
                        "[...]".to_string()
                    } else {
                        format!("<span class=\"cloze\">[...]</span>")
                    }
                } else {
                    format!("<span class=\"cloze\">{text}</span>")
                }
            })
            .into_owned()
    }

    fn extract_media_refs(question: &str, answer: &str) -> Vec<String> {
        let media_re = Regex::new(r#"(?:src|href)=["']([^"']+)["']"#).unwrap();
        let mut refs = Vec::new();
        for html in [question, answer] {
            for cap in media_re.captures_iter(html) {
                let path = cap[1].to_string();
                if !path.starts_with("http") && !refs.contains(&path) {
                    refs.push(path);
                }
            }
        }
        refs
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{CardTemplate, NoteTypeField};
    use chrono::Utc;
    use uuid::Uuid;

    fn sample_note_type() -> NoteType {
        NoteType {
            id: Uuid::new_v4(),
            name: "Basic".into(),
            fields: vec![
                NoteTypeField {
                    name: "Front".into(),
                    ord: 0,
                },
                NoteTypeField {
                    name: "Back".into(),
                    ord: 1,
                },
            ],
            templates: vec![CardTemplate {
                id: Uuid::new_v4(),
                name: "Card 1".into(),
                ord: 0,
                front: "{{Front}}".into(),
                back: "{{Front}}<hr>{{Back}}".into(),
            }],
            css: ".card { font-family: sans-serif; }".into(),
        }
    }

    #[test]
    fn renders_fields() {
        let nt = sample_note_type();
        let note = Note {
            id: Uuid::new_v4(),
            note_type_id: nt.id,
            deck_id: Uuid::new_v4(),
            field_values: vec!["Hello".into(), "World".into()],
            tags: vec![],
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        let rendered = TemplateRenderer::render(&note, &nt, &nt.templates[0]);
        assert!(rendered.question_html.contains("Hello"));
        assert!(rendered.answer_html.contains("World"));
        assert!(rendered.css.contains("sans-serif"));
    }

    #[test]
    fn renders_cloze() {
        let nt = NoteType {
            id: Uuid::new_v4(),
            name: "Cloze".into(),
            fields: vec![NoteTypeField {
                name: "Text".into(),
                ord: 0,
            }],
            templates: vec![CardTemplate {
                id: Uuid::new_v4(),
                name: "Cloze".into(),
                ord: 0,
                front: "{{cloze:Text}}".into(),
                back: "{{Text}}".into(),
            }],
            css: String::new(),
        };
        let note = Note {
            id: Uuid::new_v4(),
            note_type_id: nt.id,
            deck_id: Uuid::new_v4(),
            field_values: vec!["{{c1::answer}}".into()],
            tags: vec![],
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        let rendered = TemplateRenderer::render(&note, &nt, &nt.templates[0]);
        assert!(rendered.question_html.contains("cloze"));
    }
}
