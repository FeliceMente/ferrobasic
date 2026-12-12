Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q45 of docs/spec/level1.md: Parameter named like a module, before a dot?
    ' Show's parameter Module2 is a String. Prints 2 if Module2.Length is
    ' the parameter's length, 5 if Module2.Length is Module2's variable; a
    ' build refusal gives the diagnostic.
    ' FerroBASIC refuses it until a recording settles it.
    ' See docs/open-questions.md, Level 1.
    Show("ab")
End Sub

Sub Show (Module2 As String)
    Log(Module2.Length)
End Sub
