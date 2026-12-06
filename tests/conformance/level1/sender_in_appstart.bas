Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q22 of docs/spec/level1.md: Sender in AppStart?
    ' Prints true for a null Sender or false for a value; a build refusal
    ' gives the diagnostic.
    ' Recording run 25 (B4J 10.70): Sender is Null: true.
    ' FerroBASIC rejects this program.
    ' See docs/open-questions.md, Level 1.
    Log(Sender = Null)
End Sub
