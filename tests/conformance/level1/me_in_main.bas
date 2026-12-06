Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q14 of docs/spec/level1.md: Me as a value in Main?
    ' If accepted, prints the value B4J supplies for Main, such as a module
    ' name or null; otherwise the build gives the diagnostic.
    ' Recording run 25 (B4J 10.70): Me is the module's Java class: class
    ' b4j.example.main.
    ' FerroBASIC rejects this program.
    ' See docs/open-questions.md, Level 1.
    Log(Me)
End Sub
