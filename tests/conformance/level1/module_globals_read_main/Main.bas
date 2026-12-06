Sub Process_Globals
    Public X As Int = 5
End Sub

Sub AppStart (Args() As String)
    ' Q2 of docs/spec/level1.md: Module2 reads Main during startup?
    ' Prints 5 if Main has assigned its initializer, or 0 if Module2 sees
    ' only the default. The value comes before appstart on eager startup
    ' and after it if startup waits for Module2's first use. module2 used
    ' marks the call. B4J could also refuse the reference.
    ' Recording run 25 (B4J 10.70): Module2's Process_Globals sees
    ' Main's initializer, before AppStart: 5, appstart, module2 used.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Log("appstart")
    Module2.Touch
End Sub
