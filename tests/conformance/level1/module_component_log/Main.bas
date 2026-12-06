Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q30 of docs/spec/level1.md: Print a module name as a value?
    ' If accepted, the output shows whether B4J supplies a class name, a
    ' module name or Null. B4J can also refuse the build or raise before
    ' dispatch.
    ' Recording run 25 (B4J 10.70): null.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Log(Module2)
End Sub
