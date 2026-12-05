Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q3 of docs/spec/level1.md: Code module without Process_Globals?
    ' Prints hello if B4J accepts the module without Process_Globals; a
    ' build refusal gives the diagnostic.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Module2.Hello
End Sub
