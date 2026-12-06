Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Does the class-cast message retain JDK loader context? Yes: recording
    ' run 25 prints kind=true, cast=true, loader=true, JDK 19's checkcast text.
    ' The failing conversion is recorded in list_from_2d_array_object.
    ' A bare CCE would give kind=true, cast=false, loader=false; a retained
    ' wrapper kind=false. FerroBASIC prints the same, with the JDK's text.
    ' See docs/research/level0-semantics.md, exception messages.
    Dim Grid(2, 3) As Int
    Dim O As Object = Grid
    Dim Rows As List
    Try
        Rows.Initialize2(O)
        Log("no exception")
    Catch
        Log("kind=" & LastException.Message.StartsWith("java.lang.ClassCastException"))
        Log("cast=" & LastException.Message.Contains("cannot be cast"))
        Log("loader=" & LastException.Message.Contains("loader"))
    End Try
End Sub
