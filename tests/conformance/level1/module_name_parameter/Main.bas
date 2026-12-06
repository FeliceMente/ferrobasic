Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q7 of docs/spec/level1.md: Parameter named like a module?
    ' Prints 8 if the parameter wins; output naming Module2 would show that
    ' the module wins, and a build refusal shows a collision.
    ' Recording run 25 (B4J 10.70): the parameter wins: 8.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Show(8)
End Sub

Sub Show (Module2 As Int)
    Log(Module2)
End Sub
