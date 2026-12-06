Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q16 of docs/spec/level1.md: Compare an uninitialised instance with
    ' Null?
    ' Prints true if the reference compares equal to Null, or false if it is
    ' already distinct from Null; a build refusal gives the diagnostic.
    ' Recording run 25 (B4J 10.70): an uninitialised instance is not
    ' Null: false.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Dim p As Person
    Log(p = Null)
End Sub
