//! Sets the text of elements in XML files; everything else is copied as it is.

use std::collections::BTreeMap;

use anyhow::{Result, ensure};
use demand_protocol::v1::FilePatch;
use quick_xml::events::{BytesEnd, BytesStart, BytesText, Event};
use quick_xml::{Reader, Writer};

/// Sets the first element at each path, such as `Config.Session.MaxPlayers`, and adds it where only its parent
/// exists.
pub fn apply(text: &str, patch: &FilePatch) -> Result<String> {
    let mut left: BTreeMap<&str, &str> =
        patch.values.iter().map(|(path, value)| (path.as_str(), value.as_str())).collect();
    let mut reader = Reader::from_str(text);
    let mut writer = Writer::new(Vec::new());
    let mut at: Vec<String> = Vec::new();
    loop {
        match reader.read_event()? {
            Event::Eof => break,
            Event::Start(tag) => {
                at.push(name(&tag));
                match left.remove(at.join(".").as_str()) {
                    Some(value) => {
                        reader.read_to_end(tag.name())?;
                        element(&mut writer, tag, value)?;
                        at.pop();
                    }
                    None => writer.write_event(Event::Start(tag))?,
                }
            }
            Event::Empty(tag) => {
                at.push(name(&tag));
                match left.remove(at.join(".").as_str()) {
                    Some(value) => element(&mut writer, tag, value)?,
                    None if left.keys().any(|path| parent(path) == Some(&at.join("."))) => {
                        let end = tag.to_end().into_owned();
                        writer.write_event(Event::Start(tag))?;
                        add_missing(&mut writer, &mut left, &at.join("."))?;
                        writer.write_event(Event::End(end))?;
                    }
                    None => writer.write_event(Event::Empty(tag))?,
                }
                at.pop();
            }
            Event::End(tag) => {
                add_missing(&mut writer, &mut left, &at.join("."))?;
                writer.write_event(Event::End(tag))?;
                at.pop();
            }
            other => writer.write_event(other)?,
        }
    }
    ensure!(at.is_empty(), "the file ends in the middle");
    Ok(String::from_utf8(writer.into_inner())?)
}

fn name(tag: &BytesStart) -> String {
    tag.name().as_ref().to_owned()
}

fn parent(path: &str) -> Option<&str> {
    path.rsplit_once('.').map(|(parent, _)| parent)
}

/// Writes the values still in `left` that belong right under `within`.
fn add_missing(writer: &mut Writer<Vec<u8>>, left: &mut BTreeMap<&str, &str>, within: &str) -> Result<()> {
    let missing: Vec<&str> = left.keys().copied().filter(|path| parent(path) == Some(within)).collect();
    for path in missing {
        let value = left.remove(path).unwrap_or_default();
        element(writer, BytesStart::new(&path[within.len() + 1..]), value)?;
    }
    Ok(())
}

fn element(writer: &mut Writer<Vec<u8>>, tag: BytesStart, text: &str) -> Result<()> {
    let end = BytesEnd::new(name(&tag));
    writer.write_event(Event::Start(tag))?;
    writer.write_event(Event::Text(BytesText::new(text)))?;
    writer.write_event(Event::End(end))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::tests::patch;
    use super::*;

    #[test]
    fn elements_change_and_the_rest_stays() {
        let text = "<?xml version=\"1.0\"?>\n<C a=\"1\">\n  <!-- x -->\n  <S><Max>4</Max><Name /></S>\n  <Max>9</Max><E/>\n</C>";
        let values =
            [("C.S.Max", "16"), ("C.S.Name", "A & <B>"), ("C.S.Port", "1"), ("C.No.Where", "2"), ("C.E.Up", "3")];
        let expected = "<?xml version=\"1.0\"?>\n<C a=\"1\">\n  <!-- x -->\n  \
            <S><Max>16</Max><Name >A &amp; &lt;B&gt;</Name><Port>1</Port></S>\n  <Max>9</Max><E><Up>3</Up></E>\n</C>";
        assert_eq!(apply(text, &patch("xml", &values)).unwrap(), expected);
        assert!(apply("<C><S>", &patch("xml", &values)).is_err());
    }
}
