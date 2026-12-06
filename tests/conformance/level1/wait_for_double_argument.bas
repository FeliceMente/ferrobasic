Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q29 of docs/spec/level1.md: Double argument delivered to Wait For?
    ' wait: 5 or wait: 6 shows how it converts to Int. caught prints
    ' predicates for class-cast, bad argument and bad number errors. after
    ' marks the end of dispatch.
    ' Recording run 25 (B4J 10.70): no conversion: caught with the
    ' class-cast predicate true (the others false), then after.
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
        CallSub2(Me, "E", 5.5)
    Catch
        Log("caught")
        Log(LastException.Message.Contains("ClassCastException"))
        Log(LastException.Message.Contains("IllegalArgumentException") Or LastException.Message.Contains("signature does not match"))
        Log(LastException.Message.Contains("NumberFormatException"))
    End Try
    Log("after")
    StopMessageLoop
End Sub
