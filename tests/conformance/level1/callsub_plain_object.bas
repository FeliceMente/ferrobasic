Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q35 of docs/spec/level1.md: CallSub with a plain Object?
    ' A bare Dim creates a Java Object (recording:
    ' level0/object_dim_default). Prints true if the result is Null or false
    ' for a value. Main logs called if dispatched there. A raised error
    ' prints caught and predicates for class-cast and class-not-found
    ' errors. A build refusal gives the diagnostic.
    ' Recording run 25 (B4J 10.70): raises a class-cast error: caught,
    ' true, false.
    ' FerroBASIC rejects this program.
    ' See docs/open-questions.md, Level 1.
    Dim o As Object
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
