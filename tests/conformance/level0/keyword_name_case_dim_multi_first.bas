Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Does a local named Case build first in a Dim of two variables?
    ' Recording run 25 shows that B4J builds Dim Case As Int = 4 alone
    ' (keyword_name_case_dim_only). "declared 5" if it builds; otherwise a build
    ' refusal, with no stdout.
    ' FerroBASIC refuses it meanwhile. See docs/open-questions.md.
    Dim Case As Int = 4, Other As Int = 5
    Log("declared " & Other)
End Sub
