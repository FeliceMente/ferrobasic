Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Does a local variable named Public build when it is declared but never read?
    ' Recording run 24 shows that B4J refuses keyword_name_public at the read
    ' Log(Public + 1), not at its Dim. declared if the Dim alone builds; otherwise
    ' a build refusal, with no stdout.
    ' First refused by B4J 10.70 in recording run 25 (2026-12-06):
    ' "javac: cannot find symbol"; FerroBASIC refuses it too.
    Dim Public As Int = 4
    Log("declared")
End Sub
