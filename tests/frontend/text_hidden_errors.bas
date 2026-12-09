' TEST: check-fail
' Spec library/text, "A hidden helper" (OpenSpec change utf8-strings): the standard module Text exports only the
' functions of its spec. Its own helper Bytes$ and its C helper qbr_text_chars are not names of this file.
$EXTENSIONS:MODULES
IMPORT Text
IMPORT Bytes FROM Text
PRINT Text.Bytes$(65, 1)
PRINT Text.qbr_text_chars&("a", 1)
