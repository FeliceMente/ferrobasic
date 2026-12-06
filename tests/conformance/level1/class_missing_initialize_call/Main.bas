Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q9 of docs/spec/level1.md: does a call to Initialize build on a class
    ' that declares no Initialize Sub, and does it run Class_Globals?
    ' Recording run 25 shows that such a class builds and that a field of an
    ' instance never initialized reads its default (class_missing_initialize).
    ' after=5 if the call runs Class_Globals, whose N = 5 sets the field;
    ' after=0 if it builds and does not; a build refusal, with no stdout,
    ' if B4J refuses the call.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending. See docs/open-questions.md, Level 1.
    Dim p As Person
    p.Initialize
    Log("after=" & p.N)
End Sub
