Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q10 of docs/spec/level1.md: Log from Class_Globals?
    ' Prints cg and initialize if the statement runs, in the order they
    ' execute; only initialize if it is ignored. The build can also refuse
    ' the statement.
    ' Recording run 25 (B4J 10.70): the statement runs, before
    ' Initialize's body: cg, initialize.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Dim p As Person
    p.Initialize
End Sub
