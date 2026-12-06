Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q10 of docs/spec/level1.md: For with a Dim counter in Class_Globals?
    ' Prints 6 if the loop runs before the initializer body, 0 if it has not
    ' run by then, or a build diagnostic if the loop is refused.
    ' Recording run 25 (B4J 10.70): the loop runs before Initialize's
    ' body: 6.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Dim p As Person
    p.Initialize
End Sub
