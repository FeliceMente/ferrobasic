Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Does a Dim Const of a local named Case build when nothing reads it?
    ' Recording run 25 shows that B4J builds Dim Case As Int = 4 alone
    ' (keyword_name_case_dim_only). declared if it builds; otherwise a build
    ' refusal, with no stdout.
    ' FerroBASIC refuses it meanwhile. See docs/open-questions.md.
    Dim Const Case As Int = 4
    Log("declared")
End Sub
