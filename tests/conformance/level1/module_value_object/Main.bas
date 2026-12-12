Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q41 of docs/spec/level1.md: A module's name as an Object?
    ' Prints true if Module2's name, as a value, is Null in an Object too
    ' (as Log(Module2) prints null); false if it is an object; a build
    ' refusal gives the diagnostic.
    ' FerroBASIC refuses it until a recording settles it.
    ' See docs/open-questions.md, Level 1.
    Dim o As Object = Module2
    Log(o = Null)
End Sub
