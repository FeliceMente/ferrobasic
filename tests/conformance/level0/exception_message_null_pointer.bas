Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Does LastException.Message carry a helpful JDK NPE? Yes: recording run
    ' 25 prints kind=true, detail=true, because=true, a JEP 358 message.
    ' A bare NPE gives kind=true, detail=false, because=false, as FerroBASIC
    ' knowingly does (deviation D9). Other detail text gives detail=true,
    ' because=false. No error prints the returned type and "no exception".
    ' See docs/deviations.md, D9.
    Try
        Log(GetType(Null))
        Log("no exception")
    Catch
        Log("kind=" & LastException.Message.StartsWith("java.lang.NullPointerException"))
        Log("detail=" & LastException.Message.Contains(": "))
        Log("because=" & LastException.Message.Contains("because"))
    End Try
End Sub
