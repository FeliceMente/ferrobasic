Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q48 of docs/spec/level1.md: A variable declared Private and Public?
    ' Module2 declares V Private, then Public. Prints 2 if Main reads it, as
    ' the later declaration makes it public; a build refusal gives the
    ' diagnostic.
    ' FerroBASIC refuses it until a recording settles it.
    ' See docs/open-questions.md, Level 1.
    Log(Module2.V)
End Sub
