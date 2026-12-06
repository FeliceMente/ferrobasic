Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q12 of docs/spec/level1.md: IsInitialized before Initialize?
    ' Prints false if the instance has no initialized context or true if it
    ' already does. An error prints caught and a null-pointer predicate.
    ' A build refusal gives the diagnostic.
    ' Recording run 25 (B4J 10.70): false.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Dim p As Person
    Try
        Log(p.IsInitialized)
    Catch
        Log("caught")
        Log(LastException.Message.Contains("NullPointerException"))
    End Try
End Sub
