Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Where does an uninitialised List raise when it becomes an Object? Recording run 25
    ' (level1/initialized_wrapped_object) printed boxed=error for
    ' Dim O As Object = L followed by Initialized(O), without saying which step raised.
    ' jCore's AbsObjectWrapper.getObject raises "Object should first be initialized"
    ' for an empty wrapper, and Initialized(Null) cannot raise, so FerroBASIC raises at
    ' the conversion. If so: assign=true, add=true, map=true, sb=true.
    ' If the conversion gives Null instead: assign=null and so on.
    ' See docs/open-questions.md, "Level 1 library", L1L4.
    Dim L As List
    Try
        Dim O As Object = L
        Log("assign=" & (O = Null))
    Catch
        Log("assign=" & LastException.Message.Contains("should first be initialized"))
    End Try
    Dim Items As List
    Items.Initialize
    Try
        Items.Add(L)
        Log("add=added " & Items.Size)
    Catch
        Log("add=" & LastException.Message.Contains("should first be initialized"))
    End Try
    Dim M As Map
    Try
        Dim P As Object = M
        Log("map=" & (P = Null))
    Catch
        Log("map=" & LastException.Message.Contains("should first be initialized"))
    End Try
    Dim SB As StringBuilder
    Try
        Dim Q As Object = SB
        Log("sb=" & (Q = Null))
    Catch
        Log("sb=" & LastException.Message.Contains("should first be initialized"))
    End Try
End Sub
