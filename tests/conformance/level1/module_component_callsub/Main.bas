Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q30 of docs/spec/level1.md: Use a module name in CallSub?
    ' Prints module2 f then 7 if dispatch succeeds, or null if it finds no
    ' target. B4J can also refuse the build or raise before dispatch.
    ' Recording run 25 (B4J 10.70): dispatch succeeds: module2 f, 7.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Log(CallSub(Module2, "F"))
End Sub
