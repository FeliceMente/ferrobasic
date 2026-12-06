Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q16 of docs/spec/level1.md: Does Me compare equal to an alias of the
    ' instance? Recording run 25 shows that B4J refuses Log(Me = Other)
    ' ("Missing parameter.", class_me_identity), so Me is first held in an
    ' Object here. Prints true if Me is the instance, false if it is not; a
    ' build refusal gives the diagnostic.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Dim p As Person
    p.Initialize
    p.Show(p)
End Sub
