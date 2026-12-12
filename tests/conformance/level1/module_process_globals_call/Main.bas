Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q44 of docs/spec/level1.md: Call another module's Process_Globals?
    ' Prints module2 globals twice if Main can call Module2.Process_Globals
    ' again, once before appstart and once after; a build refusal gives the
    ' diagnostic.
    ' FerroBASIC refuses it until a recording settles it.
    ' See docs/open-questions.md, Level 1.
    Log("appstart")
    Module2.Process_Globals
End Sub
