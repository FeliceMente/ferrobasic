Sub Process_Globals
    Log("main globals")
End Sub

Sub AppStart (Args() As String)
    ' Q1 of docs/spec/level1.md: in what order do the Process_Globals of Main
    ' and of the code module Module2 run, relative to AppStart?
    ' Main's first, then Module2's, before AppStart, prints
    ' "main globals", "module2 globals", "appstart", "module2 hello".
    ' Module2's first prints "module2 globals" before "main globals".
    ' Run on first use, Module2's would print after "appstart".
    ' Recording run 25 (B4J 10.70): Main's Process_Globals runs first,
    ' then Module2's, then AppStart: main globals, module2 globals,
    ' appstart, module2 hello.
    ' FerroBASIC does not build several modules yet: the harnesses count
    ' this test as pending until it does.
    ' See docs/open-questions.md, Level 1.
    Log("appstart")
    Module2.Hello
End Sub
