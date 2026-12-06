Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q15 of docs/spec/level1.md: Convert an instance to a String?
    ' The before and after labels identify the two initialization states.
    ' The output shows which field names and values the conversion prints,
    ' their case and order, and any line breaks. A raised error prints
    ' caught and a null-pointer predicate.
    ' Recording run 25 (B4J 10.70): the same text as Log
    ' (level1/class_log_instance), before and after Initialize.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Log("before")
    Dim p As Person
    Show(p)
    p.Initialize
    Log("after")
    Show(p)
End Sub

Sub Show (p As Person)
    Try
        Log("" & p)
    Catch
        Log("caught")
        Log(LastException.Message.Contains("NullPointerException"))
    End Try
End Sub
