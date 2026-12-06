Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' L1L11: which line terminators does . refuse in B4J's Regex?
    ' JDK 19: . matches anything but LF, CR, U+0085, U+2028 and U+2029;
    ' DOTALL (option 32 or (?s)) matches them all; (?d) only refuses LF.
    ' It prints lf=false cr=false nel=false ls=false ps=false tab=true
    ' dotall=true inline-s=true unix-cr=true unix-lf=false.
    ' FerroBASIC implements JDK 19's rules. See docs/open-questions.md, Level 1 library.
    Log("lf=" & Regex.IsMatch(".", Chr(10)))
    Log("cr=" & Regex.IsMatch(".", Chr(13)))
    Log("nel=" & Regex.IsMatch(".", Chr(0x85)))
    Log("ls=" & Regex.IsMatch(".", Chr(0x2028)))
    Log("ps=" & Regex.IsMatch(".", Chr(0x2029)))
    Log("tab=" & Regex.IsMatch(".", TAB))
    Log("dotall=" & Regex.IsMatch2(".", 32, Chr(10)))
    Log("inline-s=" & Regex.IsMatch("(?s).", Chr(10)))
    Log("unix-cr=" & Regex.IsMatch("(?d).", Chr(13)))
    Log("unix-lf=" & Regex.IsMatch("(?d).", Chr(10)))
End Sub
