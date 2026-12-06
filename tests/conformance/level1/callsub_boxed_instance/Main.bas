Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q35 of docs/spec/level1.md: CallSub with an Object holding an
    ' initialized instance?
    ' Prints true if the result is Null or false for a value. Person logs
    ' instance f if dispatched there; called identifies fallback to Main. A
    ' raised error prints caught and predicates for class-cast and class-
    ' not-found errors. A build refusal gives the diagnostic.
    ' Recording run 25 (B4J 10.70): dispatches to the instance: instance
    ' f, false.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Dim p As Person
    p.Initialize
    Dim o As Object = p
    Try
        Log(CallSub(o, "F") = Null)
    Catch
        Log("caught")
        Log(LastException.Message.Contains("ClassCastException"))
        Log(LastException.Message.Contains("ClassNotFoundException"))
    End Try
End Sub

Sub F As Int
    Log("called")
    Return 7
End Sub
