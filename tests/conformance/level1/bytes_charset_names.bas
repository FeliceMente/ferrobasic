Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Which charset names does BytesToString accept? String.lookupCharset uses
    ' Charset.forName, whose names and aliases match whatever their case, and raises
    ' UnsupportedEncodingException for an unknown or illegal name. FerroBASIC knows
    ' UTF-8, US-ASCII and ISO-8859-1 under OpenJDK 19's aliases.
    ' A legal name that no charset of the JDK has is unknown too.
    ' If so: utf8=A, ascii=A, latin1=255, unknown=true, legal=true, empty=true.
    ' See docs/open-questions.md, "Level 1 library", L1L2.
    Dim A() As Byte = Array As Byte(65)
    Dim F() As Byte = Array As Byte(-1)
    Log("utf8=" & BytesToString(A, 0, 1, "utf8"))
    Log("ascii=" & BytesToString(A, 0, 1, "Ascii"))
    Log("latin1=" & Asc(BytesToString(F, 0, 1, "LATIN1").CharAt(0)))
    Try
        Log("unknown=" & BytesToString(A, 0, 1, "no such charset"))
    Catch
        Log("unknown=" & LastException.Message.Contains("UnsupportedEncodingException"))
    End Try
    Try
        Log("legal=" & BytesToString(A, 0, 1, "X-NO-SUCH-CHARSET"))
    Catch
        Log("legal=" & LastException.Message.Contains("UnsupportedEncodingException"))
    End Try
    Try
        Log("empty=" & BytesToString(A, 0, 1, ""))
    Catch
        Log("empty=" & LastException.Message.Contains("UnsupportedEncodingException"))
    End Try
End Sub
