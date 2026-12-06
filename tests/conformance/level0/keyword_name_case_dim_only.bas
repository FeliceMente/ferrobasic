Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Does a local variable named Case build when it is declared but never read?
    ' Recording run 24 shows that B4J refuses keyword_name_case at the read
    ' Log(Case + 1), not at its Dim. declared if the Dim alone builds; otherwise
    ' a build refusal, with no stdout.
    ' Recording run 25: the Dim alone builds, and the program prints declared.
    ' FerroBASIC prints the same; it refuses the read, as B4J does.
    Dim Case As Int = 4
    Log("declared")
End Sub
