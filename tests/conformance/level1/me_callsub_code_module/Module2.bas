B4J=true
Group=Default Group
ModulesStructureVersion=1
Type=StaticCode
Version=10
@EndOfDesignText@
'Static code module
Sub Process_Globals
End Sub

Sub Show
    Try
        Dim Result As Object = CallSub(Me, "F")
        If Result = Null Then Log("no result")
    Catch
        Log("caught")
    End Try
End Sub

Sub F As Int
    Log("module2 f")
    Return 1
End Sub
