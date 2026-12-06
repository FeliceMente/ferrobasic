Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Records the source-backed rule of IsDevTool (docs/research/level1-library.md,
    ' "Environment, system properties and product identity"): the name, lowercased in
    ' Locale.US and not trimmed, is compared with "b4j".
    ' Expected from the jCore source: upper=true, lower=true, other=false, spaced=false.
    ' FerroBASIC implements this rule; this probe records it for the next run.
    Log("upper=" & IsDevTool("B4J"))
    Log("lower=" & IsDevTool("b4j"))
    Log("other=" & IsDevTool("B4A"))
    Log("spaced=" & IsDevTool(" b4j"))
End Sub
