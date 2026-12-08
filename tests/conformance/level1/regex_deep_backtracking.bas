Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' L1L11, D11: how long a text can (?:a|b)* match on B4J before
    ' java.util.regex overflows the stack? Each line is a length and the
    ' match; the program ends with java.lang.StackOverflowError at the first
    ' length the JVM's stack cannot hold. JDK 21 with a 1 MB stack holds
    ' about 4,900 characters, with 512 KB about 2,000.
    ' FerroBASIC stops at 3,000 pending iterations of a backtracking group,
    ' one a character here: it prints 500 to 2000, then overflows at 4000.
    ' See docs/deviations.md, D11.
    Dim lengths() As Int = Array As Int(500, 1000, 2000, 4000, 8000, 16000, 32000)
    For Each n As Int In lengths
        Dim sb As StringBuilder
        sb.Initialize
        For i = 1 To n
            sb.Append("ab")
        Next
        Log(n & "=" & Regex.IsMatch("(?:a|b)*", sb.ToString.SubString(n)))
    Next
End Sub
