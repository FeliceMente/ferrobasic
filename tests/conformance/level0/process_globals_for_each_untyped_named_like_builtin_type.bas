Sub Process_Globals
    ' Does an untyped For Each in Process_Globals over a built-in type's name
    ' declare a module variable Object, as it does over a Type's name?
    ' Recording run 21 shows it over a Type's name
    ' (process_globals_for_each_untyped_named_like_type); no recording shows
    ' a built-in type's name, such as Long, as a loop variable. 6 if it
    ' does; otherwise a build refusal.
    ' First refused by B4J 10.70 in recording run 25 (2026-12-06):
    ' "long is not a valid identifier."
    ' FerroBASIC refuses it too. See docs/open-questions.md.
    For Each Long In Array As Int(5, 6)
    Next
End Sub

Sub AppStart (Args() As String)
    Log(Long)
End Sub
