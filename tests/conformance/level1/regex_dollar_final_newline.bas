Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' L1L11: where does $ match before a final line terminator in B4J's Regex?
    ' JDK 19: without MULTILINE, $ matches at the end and before one final
    ' LF, CRLF, CR, U+0085, U+2028 or U+2029, not before two; \Z does the
    ' same and \z only at the end. Each line is Find, then GetStart(0):
    ' lf=true/2 crlf=true/2 cr=true/2 lflf=false/-1 z-lf=false/-1
    ' Z-lf=true/2 multi=true/2 ismatch=false.
    ' FerroBASIC implements JDK 19's rules. See docs/open-questions.md, Level 1 library.
    Log("lf=" & Found("c$", 0, "abc" & Chr(10)))
    Log("crlf=" & Found("c$", 0, "abc" & Chr(13) & Chr(10)))
    Log("cr=" & Found("c$", 0, "abc" & Chr(13)))
    Log("lflf=" & Found("c$", 0, "abc" & Chr(10) & Chr(10)))
    Log("z-lf=" & Found("c\z", 0, "abc" & Chr(10)))
    Log("Z-lf=" & Found("c\Z", 0, "abc" & Chr(10)))
    Log("multi=" & Found("c$", Regex.MULTILINE, "abc" & Chr(10) & "def"))
    ' IsMatch needs the whole text: the final LF is left over.
    Log("ismatch=" & Regex.IsMatch("abc$", "abc" & Chr(10)))
End Sub

Sub Found (Pattern As String, Options As Int, Text As String) As String
    Dim m As Matcher = Regex.Matcher2(Pattern, Options, Text)
    If m.Find Then Return "true/" & m.GetStart(0)
    Return "false/-1"
End Sub
