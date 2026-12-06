Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q30 of docs/spec/level1.md: Use a module name in SubExists?
    ' Prints true, false if the module's table is searched, or two false
    ' values if the component does not resolve. B4J can also refuse the
    ' build or raise before dispatch.
    ' Recording run 25 (B4J 10.70): the module's Subs are searched:
    ' true, false.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Log(SubExists(Module2, "F"))
    Log(SubExists(Module2, "Missing"))
End Sub
