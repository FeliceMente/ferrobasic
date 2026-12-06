Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q14 of docs/spec/level1.md: Me as a value in Module2?
    ' If accepted, prints the value B4J supplies for Module2, such as a
    ' module name or null; otherwise the build gives the diagnostic.
    ' Recording run 25 (B4J 10.70): Me is the module's Java class: class
    ' b4j.example.module2.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Module2.Show
End Sub
