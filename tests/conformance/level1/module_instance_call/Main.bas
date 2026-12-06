Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q17 of docs/spec/level1.md: Call a method on another module's
    ' instance?
    ' Prints hello if both qualified calls are accepted; a refusal
    ' identifies the unsupported access.
    ' Recording run 25 (B4J 10.70): both qualified calls build: hello.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Module2.P.Initialize
    Module2.P.Hello
End Sub
