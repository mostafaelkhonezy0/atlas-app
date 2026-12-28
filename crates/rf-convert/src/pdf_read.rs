//! The words of a PDF: what "PDF → Word (text)" takes out of it, page by page.
//!
//! A PDF does not hold its text as text: it holds the drawing of it, glyph by glyph, and only a font's own table (its `ToUnicode`
//! CMap) says which letters those glyphs are. A PDF whose pages were scanned holds no glyphs at all, only a picture of the page:
//! [`document_of_pdf`] says so instead of writing an empty file.
//!
//! What is kept is the words and the line breaks; what is not kept is the layout - columns, tables, text boxes and the exact place of
//! every line - and the caller says so in the result's notes. The direction of a right-to-left line is left to Word, which shapes
//! Arabic itself once the line is a line of its own.

use std::path::Path;

use anyhow::bail;

use crate::doc::{Block, Document, Span};

/// The most a PDF may be before it is refused (it is read whole).
const MAX_PDF_BYTES: u64 = 512 * 1024 * 1024;

/// The text of every page of the PDF, in page order. A page with no text is an empty string.
pub fn text_pages(source: &Path) -> anyhow::Result<Vec<String>> {
    let size = std::fs::metadata(source).map_err(|e| anyhow::anyhow!("{}: {e}", source.display()))?.len();
    anyhow::ensure!(size <= MAX_PDF_BYTES, "the PDF is larger than {} MB", MAX_PDF_BYTES / 1024 / 1024);
    let doc = lopdf::Document::load(source).map_err(|e| anyhow::anyhow!("the PDF could not be read: {e}"))?;
    let pages = doc.get_pages();
    anyhow::ensure!(!pages.is_empty(), "the PDF has no pages");
    let mut out = Vec::with_capacity(pages.len());
    for number in pages.keys().copied() {
        // (a page whose fonts say nothing of their glyphs is a page with no text, not a failure of the whole file)
        out.push(doc.extract_text(&[number]).unwrap_or_default());
    }
    Ok(out)
}

/// The PDF read into a [`Document`]: a paragraph a line, and a page break where the source's page ended. `Err` when there is no text
/// at all to take out (a scanned PDF), said in words the person reads.
pub fn document_of_pdf(source: &Path, title: &str) -> anyhow::Result<Document> {
    let pages = text_pages(source)?;
    let words: usize = pages.iter().map(|p| p.chars().filter(|c| !c.is_whitespace()).count()).sum();
    if words == 0 {
        bail!(
            "this PDF has no text in it: its pages are pictures (a scan or a page saved as an image). Use \"Word (pictures)\" to keep \
             the pages as they look"
        );
    }
    let mut doc = Document { title: title.to_string(), ..Document::default() };
    let mut blank_pages = 0usize;
    for (n, page) in pages.iter().enumerate() {
        if n > 0 {
            doc.blocks.push(Block::PageBreak);
        }
        let mut lines = page.lines().map(str::trim_end).peekable();
        let mut wrote = false;
        while let Some(line) = lines.next() {
            let line = line.trim_end();
            // (the empty lines at the top and the bottom of a page are the page's own height, not an empty paragraph)
            if line.trim().is_empty() && !wrote {
                continue;
            }
            doc.blocks.push(Block::Para(vec![Span::plain(line.to_string())]));
            wrote = true;
        }
        // (the empty paragraphs the page ended with are dropped again)
        while matches!(doc.blocks.last(), Some(Block::Para(spans)) if spans.iter().all(|s| s.text.trim().is_empty())) {
            doc.blocks.pop();
        }
        if !wrote {
            blank_pages += 1;
        }
    }
    if blank_pages > 0 {
        let pages = if blank_pages == 1 { "1 page has".to_string() } else { format!("{blank_pages} pages have") };
        doc.notes.push(format!("{pages} no text in the PDF (a picture of the page): the Word file leaves {} empty", if blank_pages == 1 { "it" } else { "them" }));
    }
    doc.notes.push("the words are kept, the layout is not: columns, tables and the place of every line are the PDF's own and come out as plain lines".to_string());
    Ok(doc)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scan_is_refused_with_words_that_say_what_to_do_instead() {
        let dir = std::env::temp_dir().join(format!("atlas-pdfread-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a temp folder");
        let path = dir.join("empty.pdf");
        // a PDF of one empty page, written by our own writer: no words in it
        let doc = Document { title: "empty".into(), blocks: vec![], ..Document::default() };
        let fonts = crate::pdf::system_fonts();
        let mut notes = Vec::new();
        let bytes = match fonts {
            Some(f) => crate::pdf::document_pdf(&doc, &f, &mut notes).expect("a PDF"),
            None => return, // (no font on this machine to write one with)
        };
        std::fs::write(&path, bytes).expect("write");
        let e = document_of_pdf(&path, "empty").expect_err("no text");
        let said = format!("{e}");
        assert!(said.contains("no text"), "{said}");
        assert!(said.contains("pictures"), "it says which way round to use instead: {said}");
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_dir(&dir);
    }
}
