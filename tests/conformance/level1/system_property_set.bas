Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Records the source-backed rules of SetSystemProperty and GetSystemProperty
    ' (docs/research/level1-library.md, "Environment, system properties and product
    ' identity"): a property the program sets is read back, a second set replaces it,
    ' and names are case-sensitive; an empty name raises IllegalArgumentException
    ' (System.checkKey). Both names are set before any is read, so a value the machine
    ' gives them (JAVA_TOOL_OPTIONS) cannot reach the output (OD5).
    ' Expected from the jCore source: lower=two, upper=upper, empty=true.
    ' FerroBASIC implements these rules; this probe records them for the next run.
    SetSystemProperty("ferro.test.property", "one")
    SetSystemProperty("Ferro.Test.Property", "upper")
    SetSystemProperty("ferro.test.property", "two")
    Log("lower=" & GetSystemProperty("ferro.test.property", "none"))
    Log("upper=" & GetSystemProperty("Ferro.Test.Property", "none"))
    Try
        SetSystemProperty("", "x")
        Log("empty=accepted")
    Catch
        Log("empty=" & LastException.Message.Contains("IllegalArgumentException"))
    End Try
End Sub
