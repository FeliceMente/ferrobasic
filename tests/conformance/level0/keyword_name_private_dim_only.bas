Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Does a local variable named Private build when it is declared but never read?
    ' Recording run 24 shows that B4J refuses keyword_name_private at the read
    ' Log(Private + 1), not at its Dim. declared if the Dim alone builds; otherwise
    ' a build refusal, with no stdout.
    ' First refused by B4J 10.70 in recording run 25 (2026-12-06):
    ' "javac: cannot find symbol"; FerroBASIC refuses it too.
    Dim Private As Int = 4
    Log("declared")
End Sub
