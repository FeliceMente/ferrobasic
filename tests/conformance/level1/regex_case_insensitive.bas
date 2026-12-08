Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' L1L11: how does CASE_INSENSITIVE match in B4J's Regex?
    ' JDK 19: alone it folds ASCII letters only; with UNICODE_CASE (64, or
    ' (?u)) it folds other letters too, one character at a time (ß never
    ' matches SS). A class range and \p{Lu} fold too, and so does a
    ' back reference. It prints ascii=true accent=false accent-u=true
    ' inline-iu=true sharp-s=false range=true Lu=true backref=true off=false.
    ' FerroBASIC implements JDK 19's rules. See docs/open-questions.md, Level 1 library.
    Log("ascii=" & Regex.IsMatch2("abc", Regex.CASE_INSENSITIVE, "AbC"))
    Log("accent=" & Regex.IsMatch2("é", Regex.CASE_INSENSITIVE, "É"))
    Log("accent-u=" & Regex.IsMatch2("é", Regex.CASE_INSENSITIVE + 64, "É"))
    Log("inline-iu=" & Regex.IsMatch("(?iu)é", "É"))
    Log("sharp-s=" & Regex.IsMatch("(?iu)straße", "STRASSE"))
    Log("range=" & Regex.IsMatch("(?i)[a-z]", "Q"))
    Log("Lu=" & Regex.IsMatch("(?i)\p{Lu}", "a"))
    Log("backref=" & Regex.IsMatch("(?i)(a)\1", "aA"))
    Log("off=" & Regex.IsMatch("(?i)a(?-i)b", "AB"))
End Sub
