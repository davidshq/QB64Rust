IMPORT Words
IMPORT Tidy, Twice FROM Words

SUB TestQualified
    AssertEqualStr "[a]", Words.Tidy$("  a "), "a name written with the module's"
END SUB

SUB TestBareInAnIncludedFile
    AssertEqualStr "[a] 6", Shown$(" a"), "names imported bare, used in an included file"
END SUB

'$INCLUDE:'user.bm'
