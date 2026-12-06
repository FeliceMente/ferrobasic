Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q15 of docs/spec/level1.md: GetType of an instance?
    ' The before and after labels identify the two initialization states.
    ' The output shows the B4J class name, for example b4j.example.person,
    ' or a null or default type name before Initialize. A raised error
    ' prints caught and a null-pointer predicate.
    ' Recording run 25 (B4J 10.70): b4j.example.person, before and after
    ' Initialize.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Log("before")
    Dim p As Person
    Show(p)
    p.Initialize
    Log("after")
    Show(p)
End Sub

Sub Show (p As Person)
    Try
        Log(GetType(p))
    Catch
        Log("caught")
        Log(LastException.Message.Contains("NullPointerException"))
    End Try
End Sub
