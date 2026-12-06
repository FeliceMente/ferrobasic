Sub Process_Globals
    ' Does an untyped For Each in Process_Globals over the built-in type's
    ' name String declare a module variable Object, as it does over a Type's name
    ' (process_globals_for_each_untyped_named_like_type)? Recording run 25
    ' shows that B4J refuses one over Long ("long is not a valid identifier.",
    ' process_globals_for_each_untyped_named_like_builtin_type), perhaps
    ' because long is a Java keyword; int is one too, string and map are not.
    ' 6 if it declares the variable; otherwise a build refusal.
    ' FerroBASIC refuses it meanwhile. See docs/open-questions.md.
    For Each String In Array As Int(5, 6)
    Next
End Sub

Sub AppStart (Args() As String)
    Log(String)
End Sub
