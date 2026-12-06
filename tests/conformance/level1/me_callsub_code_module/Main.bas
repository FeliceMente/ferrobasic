Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q14 of docs/spec/level1.md: Me as a CallSub target in Module2?
    ' Prints module2 f if the call dispatches to Module2, main f if it
    ' dispatches to Main, no result if it returns Null, or caught if it
    ' raises. B4J may refuse Me here.
    ' Recording run 25 (B4J 10.70): the call dispatches to Module2:
    ' module2 f.
    ' FerroBASIC does not build several modules yet; the harnesses count
    ' this test as pending.
    ' See docs/open-questions.md, Level 1.
    Module2.Show
End Sub

Sub F As Int
    Log("main f")
    Return 1
End Sub
