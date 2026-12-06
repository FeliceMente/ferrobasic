Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' What do BytesToString and CharsToString report for a range past the array's end?
    ' OpenJDK 19's String.checkBoundsOffCount raises StringIndexOutOfBoundsException
    ' with "Range [1, 1 + 3) out of bounds for length 3"; FerroBASIC gives that text.
    ' level1/bytes_length_rest recorded only that it is an IndexOutOfBoundsException.
    ' See docs/open-questions.md, "Level 1 library", L1L1.
    Dim B() As Byte = Array As Byte(65, 66, 67)
    Dim C() As Char = Array As Char("a", "b", "c")
    Try
        Log(BytesToString(B, 1, 3, "UTF-8"))
    Catch
        Log(LastException.Message)
    End Try
    Try
        Log(CharsToString(C, 2, -1))
    Catch
        Log(LastException.Message)
    End Try
End Sub
