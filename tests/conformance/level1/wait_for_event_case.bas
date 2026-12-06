Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q29 of docs/spec/level1.md: Event name case and Wait For precedence?
    ' wait: 5 shows the differently cased call resumed the wait and took
    ' precedence over the regular Sub; regular: 5 shows the ordinary Sub got
    ' the event; caught prints predicates for class-cast, bad argument and
    ' bad number errors. after marks the end of dispatch.
    ' Recording run 25 (B4J 10.70): the differently cased call resumes
    ' the wait, which takes precedence over the regular Sub: wait: 5,
    ' after.
    ' FerroBASIC rejects this program.
    ' See docs/open-questions.md, Level 1.
    Observe
    CallSubDelayed(Me, "Dispatch")
    StartMessageLoop
End Sub

Sub Observe
    Wait For E (V As Int)
    Log("wait: " & V)
End Sub

Sub Dispatch
    Try
        CallSub2(Me, "e", 5)
    Catch
        Log("caught")
        Log(LastException.Message.Contains("ClassCastException"))
        Log(LastException.Message.Contains("IllegalArgumentException") Or LastException.Message.Contains("signature does not match"))
        Log(LastException.Message.Contains("NumberFormatException"))
    End Try
    Log("after")
    StopMessageLoop
End Sub

Sub E (V As Int)
    Log("regular: " & V)
End Sub
