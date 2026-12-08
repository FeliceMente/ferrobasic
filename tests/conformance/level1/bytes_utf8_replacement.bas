Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' How does BytesToString replace malformed UTF-8 on the recording JDK (19)? The
    ' constructor leaves it unspecified; OpenJDK 19's String.decodeUTF8_UTF16 replaces
    ' an encoded surrogate with one U+FFFD, each byte of an overlong form or of a code
    ' point beyond U+10FFFF with one, and a sequence cut short by the end with one.
    ' If so: surrogate=65533, overlong=65533,65533, cut=65,65533, beyond=65533,65533,65533,65533,
    ' f5=65533,65, lead=65533,65533.
    ' Other policies print their own UTF-16 units. FerroBASIC follows OpenJDK 19's source.
    ' See docs/open-questions.md, "Level 1 library", L1L2.
    Log("surrogate=" & Units(Array As Byte(-19, -96, -128)))
    Log("overlong=" & Units(Array As Byte(-64, -128)))
    Log("cut=" & Units(Array As Byte(65, -30, -126)))
    Log("beyond=" & Units(Array As Byte(-12, -112, -128, -128)))
    Log("f5=" & Units(Array As Byte(-11, 65)))
    Log("lead=" & Units(Array As Byte(-31, -31)))
End Sub

Sub Units (B() As Byte) As String
    Dim S As String = BytesToString(B, 0, B.Length, "UTF-8")
    Dim Result As String = ""
    For I = 0 To S.Length - 1
        If I > 0 Then Result = Result & ","
        Result = Result & Asc(S.CharAt(I))
    Next
    Return Result
End Sub
