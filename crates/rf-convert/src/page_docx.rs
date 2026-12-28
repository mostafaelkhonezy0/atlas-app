//! Pages of a PDF as one Word file: a page of the PDF is a page of the DOCX, the page's own size, the picture filling it with no
//! margin. The words are not text, so nothing on the page can be edited: that is what "PDF → Word (pictures)" promises, and the
//! other way round is [`crate::pdf_read`]'s text.
//!
//! The page setup is a Word *section*: every page but the last carries its own `<w:sectPr>` in the paragraph that ends it, so a PDF
//! whose pages differ in size keeps them.

use std::fmt::Write as _;
use std::io::Write as _;

use anyhow::Context as _;

/// One page of the source: its picture, and the page's size in points (1/72 inch).
pub struct PageImage {
    /// The page as PNG bytes.
    pub png: Vec<u8>,
    /// The picture's size in pixels (what was drawn), for the log and for the test.
    pub width_px: u32,
    pub height_px: u32,
    /// The PDF page's size in points (1/72 inch): the Word page's size.
    pub width_pt: f32,
    pub height_pt: f32,
}

/// One point is 12700 EMU (the drawing unit) and 20 twips (the page unit).
const EMU_A_POINT: f64 = 12700.0;
const TWIPS_A_POINT: f64 = 20.0;

/// The `<w:sectPr>` of a page: its size, and no margin at all, so the picture is the whole page.
fn section(page: &PageImage) -> String {
    let w = (page.width_pt as f64 * TWIPS_A_POINT).round().max(1.0) as u64;
    let h = (page.height_pt as f64 * TWIPS_A_POINT).round().max(1.0) as u64;
    format!(
        "<w:sectPr><w:pgSz w:w=\"{w}\" w:h=\"{h}\"/><w:pgMar w:top=\"0\" w:right=\"0\" w:bottom=\"0\" w:left=\"0\" w:header=\"0\" w:footer=\"0\" w:gutter=\"0\"/></w:sectPr>"
    )
}

/// The pages as a DOCX file's bytes, one page each.
pub fn docx_of_pages(pages: &[PageImage]) -> anyhow::Result<Vec<u8>> {
    anyhow::ensure!(!pages.is_empty(), "the PDF has no pages");
    let mut body = String::new();
    for (i, page) in pages.iter().enumerate() {
        let id = i + 1;
        let w = (page.width_pt as f64 * EMU_A_POINT).round().max(1.0) as u64;
        let h = (page.height_pt as f64 * EMU_A_POINT).round().max(1.0) as u64;
        // (the section properties go last in the paragraph's properties, and the paragraph that carries them ends the section)
        let sect = if id < pages.len() { section(page) } else { String::new() };
        let _ = write!(
            body,
            "<w:p><w:pPr><w:spacing w:before=\"0\" w:after=\"0\" w:line=\"240\" w:lineRule=\"auto\"/><w:jc w:val=\"center\"/>{sect}</w:pPr>\
             <w:r><w:rPr><w:sz w:val=\"2\"/></w:rPr><w:drawing><wp:inline distT=\"0\" distB=\"0\" distL=\"0\" distR=\"0\">\
             <wp:extent cx=\"{w}\" cy=\"{h}\"/><wp:docPr id=\"{id}\" name=\"Page {id}\"/>\
             <a:graphic><a:graphicData uri=\"http://schemas.openxmlformats.org/drawingml/2006/picture\"><pic:pic>\
             <pic:nvPicPr><pic:cNvPr id=\"{id}\" name=\"page{id}.png\"/><pic:cNvPicPr/></pic:nvPicPr>\
             <pic:blipFill><a:blip r:embed=\"rId{}\"/><a:stretch><a:fillRect/></a:stretch></pic:blipFill>\
             <pic:spPr><a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"{w}\" cy=\"{h}\"/></a:xfrm>\
             <a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></pic:spPr></pic:pic></a:graphicData></a:graphic>\
             </wp:inline></w:drawing></w:r></w:p>",
            id + 9
        );
    }
    // the last section's properties are the body's own
    let last = section(pages.last().expect("pages is not empty"));
    let document = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" xmlns:wp=\"http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing\" xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" xmlns:pic=\"http://schemas.openxmlformats.org/drawingml/2006/picture\"><w:body>{body}{last}</w:body></w:document>"
    );
    let mut rels = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles\" Target=\"styles.xml\"/>",
    );
    for i in 1..=pages.len() {
        let _ = write!(
            rels,
            "<Relationship Id=\"rId{}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/image\" Target=\"media/page{i}.png\"/>",
            i + 9
        );
    }
    rels.push_str("</Relationships>");
    let content_types = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Default Extension=\"png\" ContentType=\"image/png\"/><Override PartName=\"/word/document.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml\"/><Override PartName=\"/word/styles.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml\"/></Types>";
    let root_rels = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"word/document.xml\"/></Relationships>";
    let styles = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<w:styles xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"><w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii=\"Calibri\" w:hAnsi=\"Calibri\" w:cs=\"Calibri\"/><w:sz w:val=\"22\"/></w:rPr></w:rPrDefault></w:docDefaults><w:style w:type=\"paragraph\" w:default=\"1\" w:styleId=\"Normal\"><w:name w:val=\"Normal\"/></w:style></w:styles>";

    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let deflated = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let stored = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let mut put = |name: &str, data: &[u8], opts: zip::write::SimpleFileOptions| -> anyhow::Result<()> {
        zip.start_file(name, opts)?;
        zip.write_all(data)?;
        Ok(())
    };
    put("[Content_Types].xml", content_types.as_bytes(), deflated)?;
    put("_rels/.rels", root_rels.as_bytes(), deflated)?;
    put("word/document.xml", document.as_bytes(), deflated)?;
    put("word/_rels/document.xml.rels", rels.as_bytes(), deflated)?;
    put("word/styles.xml", styles.as_bytes(), deflated)?;
    for (i, page) in pages.iter().enumerate() {
        // (a PNG is compressed already)
        put(&format!("word/media/page{}.png", i + 1), &page.png, stored)?;
    }
    let bytes = zip.finish().context("the DOCX could not be finished")?.into_inner();
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(w_pt: f32, h_pt: f32) -> PageImage {
        PageImage { png: vec![0x89, b'P', b'N', b'G'], width_px: 100, height_px: 200, width_pt: w_pt, height_pt: h_pt }
    }

    #[test]
    fn every_page_is_a_word_page_of_its_own_size() {
        let bytes = docx_of_pages(&[page(595.0, 842.0), page(842.0, 595.0)]).expect("a DOCX");
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).expect("a ZIP");
        let mut document = String::new();
        std::io::Read::read_to_string(&mut zip.by_name("word/document.xml").expect("document.xml"), &mut document).expect("read");
        // A4 in twips, then the landscape page
        assert!(document.contains("<w:pgSz w:w=\"11900\" w:h=\"16840\"/>"), "{document}");
        assert!(document.contains("<w:pgSz w:w=\"16840\" w:h=\"11900\"/>"), "{document}");
        // one drawing a page, each the page's size in EMU
        assert_eq!(document.matches("<w:drawing>").count(), 2);
        assert!(document.contains("cx=\"7556500\" cy=\"10693400\""), "A4 in EMU: {document}");
        assert!(zip.by_name("word/media/page2.png").is_ok(), "a picture a page");
    }

    #[test]
    fn a_pdf_with_no_page_is_refused() {
        assert!(docx_of_pages(&[]).is_err());
    }
}
