//! Markdown Tools: outline numbering for Markdown headings.

mod numbering;

use openidea_plugin::{Error, Invocation, Plugin, register_plugin};

#[derive(Default)]
struct MarkdownTools;

impl Plugin for MarkdownTools {
    fn run_command(&mut self, id: &str, ctx: &Invocation, _arg: Option<&str>) -> Result<Option<String>, Error> {
        let editor = ctx.editor().ok_or("no focused editor")?;
        if editor.language() != "markdown" {
            return Ok(None);
        }
        let doc = editor.document()?;
        let after = match id {
            "number-headings" => numbering::number_headings(&doc.text, 1),
            "remove-heading-numbers" => numbering::unnumber_headings(&doc.text),
            other => return Err(Error::NotFound(format!("command {other}"))),
        };
        if let Some(edit) = numbering::text_edit(&doc.text, &after) {
            editor.apply_edits(doc.version, &[edit])?;
        }
        Ok(None)
    }
}

register_plugin!(MarkdownTools);
