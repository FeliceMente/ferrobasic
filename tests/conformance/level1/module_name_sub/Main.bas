Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q7 of docs/spec/level1.md: Sub named like a module?
    ' Prints 9 if the bare expression calls the Sub; output naming Module2
    ' would show that the module wins, and a build refusal shows a
    ' collision.
    ' Recording run 25 (B4J 10.70): the module wins over the Sub, and a
    ' module's name as a value is Null: null (as
    ' level1/module_component_log).
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Log(Module2)
End Sub

Sub Module2 As Int
    Return 9
End Sub
