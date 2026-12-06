Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Q3 of docs/spec/level1.md: Code module without Process_Globals?
    ' Prints hello if B4J accepts the module without Process_Globals; a
    ' build refusal gives the diagnostic.
    ' First refused by B4J 10.70 in recording run 25 (2026-12-06):
    ' "Sub process_globals is missing."
    ' FerroBASIC refuses it too. See docs/open-questions.md.
    Module2.Hello
End Sub
