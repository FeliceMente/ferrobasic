Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' L1L11: which empty fields does B4J's Regex.Split keep?
    ' JDK 19 (Pattern.split with limit 0): trailing empty fields are
    ' dropped, a leading one is kept when the first match has a width, a
    ' text without a match is one field, even when empty. Each line is
    ' the count, then the fields between brackets:
    ' trailing=2 [a][b] leading=2 [][a] empty=1 [] all=0 chars=3 [a][b][c]
    ' middle=3 [a][][b].
    ' FerroBASIC implements JDK 19's rules. See docs/open-questions.md, Level 1 library.
    Log("trailing=" & Fields(Regex.Split(",", "a,b,,")))
    Log("leading=" & Fields(Regex.Split(",", ",a")))
    Log("empty=" & Fields(Regex.Split(",", "")))
    Log("all=" & Fields(Regex.Split(",", ",,,")))
    Log("chars=" & Fields(Regex.Split("", "abc")))
    Log("middle=" & Fields(Regex.Split(",", "a,,b")))
End Sub

Sub Fields (Parts() As String) As String
    Dim sb As StringBuilder
    sb.Initialize
    sb.Append(Parts.Length)
    If Parts.Length > 0 Then sb.Append(" ")
    For Each p As String In Parts
        sb.Append("[").Append(p).Append("]")
    Next
    Return sb.ToString
End Sub
