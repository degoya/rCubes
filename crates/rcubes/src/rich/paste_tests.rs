//! What Word, the browsers and the office programs put on the clipboard, as they write it -
//! shortened -: the allowed formats stay, nothing loads, nothing runs.

use super::{Keep, from_clipboard};
use crate::rich::doc::{Document, html_in::from_html};

/// Word 365, CF_HTML: the fragment of a heading, an empty line, a run, a bulleted and a
/// numbered list, with its conditional comments.
const WORD: &str = r#"<!--[if gte mso 9]><xml><w:WordDocument><w:View>Normal</w:View></w:WordDocument></xml><![endif]-->
<link rel=themeData href="file:///C:/Users/ada/AppData/Local/Temp/msohtmlclip1/01/clip_themedata.thmx">
<style><!-- @font-face {font-family:"Cambria Math"; src:url("https://fonts.test/c.woff")} p.MsoNormal {margin:0cm} --></style>
<h1><span lang=DE style='mso-ansi-language:DE'>Angebot<o:p></o:p></span></h1>
<p class=MsoNormal><o:p>&nbsp;</o:p></p>
<p class=MsoNormal><b><span style='font-size:11.0pt;color:black'>Fett</span></b><span
style='color:red'> und rot</span>, <a href="https://example.test/a?b=1"><span style='color:#0563C1'>ein
Link</span></a><o:p></o:p></p>
<p class=MsoListParagraphCxSpFirst style='text-indent:-18.0pt;mso-list:l0 level1 lfo1'><![if !supportLists]><span
style='font-family:Symbol;mso-fareast-font-family:Symbol'><span style='mso-list:Ignore'>·<span
style='font:7.0pt "Times New Roman"'>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; </span></span></span><![endif]>Erstens<o:p></o:p></p>
<p class=MsoListParagraphCxSpLast style='margin-left:72.0pt;text-indent:-18.0pt;mso-list:l0 level2 lfo1'><![if !supportLists]><span
style='font-family:"Courier New"'><span style='mso-list:Ignore'>o<span
style='font:7.0pt "Times New Roman"'>&nbsp;&nbsp; </span></span></span><![endif]>Tiefer<o:p></o:p></p>
<p class=MsoListParagraph style='text-indent:-18.0pt;mso-list:l1 level1 lfo2'><![if !supportLists]><span><span
style='mso-list:Ignore'>1.<span style='font:7.0pt "Times New Roman"'>&nbsp;&nbsp; </span></span></span><![endif]>Nummer<o:p></o:p></p>
<!--[if gte vml 1]><v:shape><v:imagedata src="file:///C:/Temp/image001.png"/></v:shape><![endif]-->
<![if !vml]><img width=120 height=80 src="file:///C:/Temp/clip_image001.png" alt="Logo" v:shapes="x"><![endif]>"#;

/// Chrome: every computed style written out, the page's white and dark grey with it.
const CHROME: &str = r#"<meta charset='utf-8'><h2 style="font-size: 24px; font-weight: 600; color: rgb(31, 35, 40); background-color: rgb(255, 255, 255);">Release</h2><p style="color: rgb(31, 35, 40); font-family: -apple-system, &quot;Segoe UI&quot;; font-size: 16px; font-weight: 400; background-color: rgb(255, 255, 255);"><span style="color: rgb(31, 35, 40); background-color: rgb(255, 255, 255); font-weight: 400;">Text with<span>&nbsp;</span></span><strong style="font-weight: 600;">bold</strong><span style="background-color: rgba(0, 0, 0, 0);">, </span><mark style="background-color: rgb(255, 248, 197);">marked</mark></p><ul><li style="margin-top: 0.25em;" onclick="steal()">point</li></ul><img src="https://tracker.test/p.gif?id=7" width="1" height="1" style="display:none"><img src="https://cdn.test/chart.png" alt="Chart"><script>steal()</script><iframe src="https://evil.test/"></iframe><a href="javascript:steal()">no link</a>"#;

/// Google Docs wraps everything in a `b` that is not bold.
const DOCS: &str = r#"<meta charset="utf-8"><b style="font-weight:normal;" id="docs-internal-guid-1"><p dir="ltr" style="line-height:1.38;"><span style="font-size:11pt;font-family:Arial;color:#000000;background-color:transparent;font-weight:400;font-style:normal;text-decoration:none;">plain </span><span style="font-size:11pt;color:#000000;background-color:transparent;font-weight:700;">bold</span></p></b>"#;

fn pasted(html: &str, keep: Keep) -> Document {
    let (doc, cut) = from_clipboard(html, keep);
    assert!(!cut);
    let written = doc.to_html();
    for foreign in [
        "file:",
        "src",
        "tracker",
        "cdn.test",
        "evil",
        "steal",
        "fonts.test",
        "mso",
        "class",
        "xml",
        "javascript",
        "onclick",
        "<img",
        "style=\"\"",
    ] {
        assert!(!written.contains(foreign), "{foreign}: {written}");
    }
    assert_eq!(from_html(&written).0, doc, "what is stored comes back");
    doc
}

#[test]
fn word_keeps_its_formats_and_its_lists() {
    let doc = pasted(WORD, Keep::Formats);
    assert_eq!(
        doc.to_html(),
        "<h1 style=\"margin:0px 0px 0px 0px;font-weight:normal;font-size:14px\">\
         <span style=\"font-size:27px\"><b>Angebot</b></span></h1><div><br></div>\
         <div><span style=\"font-size:15px\"><b>Fett</b></span>\
         <span style=\"color:#ff0000\"> und rot</span>, \
         <a href=\"https://example.test/a?b=1\">ein Link</a></div>\
         <ul><li>Erstens<ul><li>Tiefer</li></ul></li></ul><ol><li>Nummer</li></ol>\
         <div>[Logo]</div>"
    );
    assert_eq!(
        doc.to_text(),
        "Angebot\n\nFett und rot, ein Link\n- Erstens\n  - Tiefer\n1. Nummer\n[Logo]"
    );
}

#[test]
fn a_browsers_page_colours_stay_behind_and_its_marks_come_along() {
    let doc = pasted(CHROME, Keep::Formats);
    let html = doc.to_html();
    assert!(
        !html.contains("#ffffff") && html.matches("#1f2328").count() == 1,
        "{html}"
    );
    assert!(!html.contains("#000000"), "nothing painted is no black");
    assert!(
        html.contains("<span style=\"font-size:16px\"><b>bold</b></span>"),
        "{html}"
    );
    assert!(
        html.contains("color:#1f2328;background-color:#fff8c5;"),
        "{html}"
    );
    assert!(html.contains("<ul><li>point</li></ul>"), "{html}");
    assert!(html.contains("[Chart]no link"), "{html}");
    assert!(doc.to_text().contains("Text with\u{a0}bold, marked"));
}

#[test]
fn a_weight_taken_back_is_not_bold() {
    let doc = pasted(DOCS, Keep::Formats);
    let block = &doc.blocks()[0];
    assert_eq!(block.text(), "plain bold");
    assert!(!block.format_at(1).bold && block.format_at(8).bold);
}

#[test]
fn only_the_meaning_is_kept_when_that_is_wanted() {
    let html = pasted(WORD, Keep::Meaning).to_html();
    // A heading is a meaning, and looks like one.
    let (heading, rest) = html.split_once("</h1>").expect("a heading");
    assert!(heading.contains("<b>Angebot</b>"), "{html}");
    assert!(!rest.contains("style"), "{html}");
    for kept in [
        "<b>Fett</b>",
        "<a href=\"https://example.test/a?b=1\">",
        "<ul><li>Erstens",
    ] {
        assert!(html.contains(kept), "{kept}: {html}");
    }
}

#[test]
fn rubbish_and_nothing_are_no_trouble() {
    for html in [
        "",
        "Version:0.9\r\nStartHTML:-1",
        "<",
        "<!--[if",
        "<p style='mso-list:l0 level1'>",
    ] {
        for keep in [Keep::Formats, Keep::Meaning] {
            let _ = from_clipboard(html, keep);
        }
    }
}

/// Raised words are what the writer meant, also where only the meaning is kept.
#[test]
fn superscript_comes_along_from_other_programs() {
    let chrome = "<span style=\"color: rgb(31, 35, 40); font-size: 16px;\">x</span>\
        <sup style=\"color: rgb(31, 35, 40); font-size: 13.3333px; vertical-align: super;\">2</sup>";
    for keep in [Keep::Meaning, Keep::Formats] {
        let written = pasted(chrome, keep).to_html();
        assert!(written.contains("<sup>2</sup>"), "{written}");
        assert!(!written.contains("13px"), "{written}");
    }
}
