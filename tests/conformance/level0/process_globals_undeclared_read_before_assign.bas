Sub Process_Globals
    ' Does an assignment of an integer in Process_Globals still declare a
    ' module String when the name is read there before it? Recording run 25
    ' shows that the assignment alone declares one
    ' (process_globals_undeclared_assign), and in a Sub B4J refuses a read
    ' before an untyped For Each declares the name (for_each_untyped_read_before).
    ' A build refusal ("used before it was assigned any value"), with no stdout,
    ' or the output below: before=[] if the read sees the String, before=[null]
    ' if it sees an Object, then after=9 and type=java.lang.String.
    ' FerroBASIC refuses it meanwhile. See docs/open-questions.md.
    Log("before=[" & u & "]")
    u = 9
End Sub

Sub AppStart (Args() As String)
    Log("after=" & u)
    Log("type=" & GetType(u))
End Sub
