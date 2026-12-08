Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Is an uninitialised List, Map or StringBuilder equal to Null? FerroBASIC compares
    ' the Object it holds, Null while it is uninitialised: list=true, map=true, sb=true,
    ' then ready=false once the List is initialised. If B4J compares the wrapper itself,
    ' which is never null, the first three are false; if the comparison unwraps it with
    ' getObject, it raises: list=error.
    ' See docs/open-questions.md, "Level 1 library", L1L4.
    Dim L As List
    Try
        Log("list=" & (L = Null))
    Catch
        Log("list=error")
    End Try
    Dim M As Map
    Try
        Log("map=" & (M = Null))
    Catch
        Log("map=error")
    End Try
    Dim SB As StringBuilder
    Try
        Log("sb=" & (SB = Null))
    Catch
        Log("sb=error")
    End Try
    L.Initialize
    Log("ready=" & (L = Null))
End Sub
