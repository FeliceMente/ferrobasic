Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Records the source-backed rules of SetSystemProperty and GetSystemProperty
    ' (docs/research/level1-library.md, "Environment, system properties and product
    ' identity"): a property the program sets is read back, a second set replaces it,
    ' names are case-sensitive, a missing name gives the default, and an empty name
    ' raises IllegalArgumentException (System.checkKey).
    ' Expected from the jCore source: before=none, after=two, case=none, empty=true.
    ' FerroBASIC implements these rules; this probe records them for the next run.
    Log("before=" & GetSystemProperty("ferro.test.property", "none"))
    SetSystemProperty("ferro.test.property", "one")
    SetSystemProperty("ferro.test.property", "two")
    Log("after=" & GetSystemProperty("ferro.test.property", "none"))
    Log("case=" & GetSystemProperty("Ferro.Test.Property", "none"))
    Try
        SetSystemProperty("", "x")
        Log("empty=accepted")
    Catch
        Log("empty=" & LastException.Message.Contains("IllegalArgumentException"))
    End Try
End Sub
