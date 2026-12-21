//! A source file saved in an old BASIC editor's binary form, not as text (spec `compiler/pipeline`, "A file
//! saved in a binary form"). QuickBASIC 4.5 saves a program so unless told to save it as text, and BASIC PDS 7.1's
//! QBX and Visual Basic for DOS have forms of their own. The lexer makes such a file one [`BinaryFile`] token, and
//! the parser reports it once, in place of the parse errors its bytes would give.
//!
//! [`BinaryFile`]: crate::SyntaxKind::BinaryFile

/// The editor that saved a binary file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinaryForm {
    QuickBasic45,
    Qbx71,
    VbDos,
    /// A file that starts with 0xFC and another number than those three. Ten such files were found among the
    /// community's programs on 2026-12-20, all with 0x13, among them copies of the samples `REMLINE.BAS`,
    /// `SORTDEMO.BAS` and `TORUS.BAS`. Which editor saved them is not known.
    Other,
}

impl BinaryForm {
    /// The binary form `bytes` are saved in, if any, told as QB64pe's IDE tells it (`BinaryFormatCheck` in
    /// `source\ide\ide_converters.bas`): the file holds a zero byte, and its first two bytes, as a 16-bit number
    /// with the low byte first, are 252 (QuickBASIC 4.5), 764 (QBX 7.1) or 2300 (Visual Basic for DOS). QB64pe
    /// takes a file with any other number as text; here every file that starts with 0xFC and holds a zero byte is
    /// a binary file ([`BinaryForm::Other`]). Text never starts so: 0xFC is no letter, digit or punctuation of
    /// BASIC.
    pub fn of(bytes: &[u8]) -> Option<BinaryForm> {
        let form = match bytes {
            [0xFC, 0x00, ..] => BinaryForm::QuickBasic45,
            [0xFC, 0x02, ..] => BinaryForm::Qbx71,
            [0xFC, 0x08, ..] => BinaryForm::VbDos,
            [0xFC, _, ..] => BinaryForm::Other,
            _ => return None,
        };
        bytes.contains(&0).then_some(form)
    }

    /// The error for a file of this form: what the file is, and how to get its text. The menu's words are those
    /// of each editor's "Save As" dialog (read in `QB.EXE` of QuickBASIC 4.5 and `QBX.EXE` of BASIC PDS 7.1).
    pub fn message(self) -> String {
        match self {
            BinaryForm::QuickBasic45 => "this file is in QuickBASIC 4.5's binary format, not text: open it in \
                 QuickBASIC 4.5 and save it with File, Save As, \"Text - Readable by Other Programs\", or convert it \
                 with QB64pe's `QB45BIN`"
                .into(),
            BinaryForm::Qbx71 => "this file is in the binary format of BASIC PDS 7.1's QBX, not text: open it in QBX \
                 and save it with File, Save As, \"Text - Readable by other programs\""
                .into(),
            BinaryForm::VbDos => "this file is in Visual Basic for DOS's binary format, not text: open it in Visual \
                 Basic for DOS and save it as text"
                .into(),
            BinaryForm::Other => "this file is in an old BASIC editor's binary format, not text: open it in the \
                 QuickBASIC that saved it and save it as text"
                .into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::BinaryForm;

    #[test]
    fn a_binary_file_is_told_by_its_first_two_bytes() {
        assert_eq!(
            BinaryForm::of(&[0xFC, 0x00, 0x01, 0x00]),
            Some(BinaryForm::QuickBasic45)
        );
        assert_eq!(BinaryForm::of(&[0xFC, 0x02, 0x01, 0x00]), Some(BinaryForm::Qbx71));
        assert_eq!(BinaryForm::of(&[0xFC, 0x08, 0x01, 0x00]), Some(BinaryForm::VbDos));
        assert_eq!(BinaryForm::of(&[0xFC, 0x13, 0x00, 0x00]), Some(BinaryForm::Other));
    }

    #[test]
    fn each_form_has_its_own_message() {
        let forms = [
            (BinaryForm::QuickBasic45, "QuickBASIC 4.5's binary format"),
            (BinaryForm::Qbx71, "BASIC PDS 7.1's QBX"),
            (BinaryForm::VbDos, "Visual Basic for DOS's binary format"),
            (BinaryForm::Other, "an old BASIC editor's binary format"),
        ];
        for (form, words) in forms {
            assert!(form.message().contains(words), "{form:?}");
            assert!(form.message().contains("not text"), "{form:?}");
        }
    }

    #[test]
    fn text_is_no_binary_file() {
        assert_eq!(BinaryForm::of(b""), None);
        assert_eq!(BinaryForm::of(b"PRINT 1\n"), None);
        assert_eq!(BinaryForm::of(&[0xFC]), None);
        // 0xFC first in a file with no zero byte.
        assert_eq!(BinaryForm::of(&[0xFC, 0x13, b'A']), None);
        assert_eq!(BinaryForm::of(&[0xFC, 0x02, b'A']), None);
        assert_eq!(BinaryForm::of(&[0xFC, 0x08, b'A']), None);
        // A zero byte alone does not make one.
        assert_eq!(BinaryForm::of(b"PRINT \"\0\"\n"), None);
    }
}
