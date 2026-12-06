Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q8 of docs/spec/level1.md: Cross-module type spelled Pt?
    ' If the declaration builds, prints the record with X set to 7 and its
    ' JVM class name (for example b4j.example.module2$_pt); otherwise the
    ' diagnostic identifies the rejected spelling.
    ' Recording run 25 (B4J 10.70): the bare name builds:
    ' [IsInitialized=true, X=7], b4j.example.module2$_pt.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Dim p As Pt
    p.Initialize
    p.X = 7
    Log(p)
    Log(GetType(p))
End Sub
