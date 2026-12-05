B4J=true
Group=Default Group
ModulesStructureVersion=1
Type=Class
Version=10
@EndOfDesignText@
'Class module
#Event: Done (V As Int)

Sub Class_Globals
    Private Target As Object
    Private EventName As String
End Sub

Sub Initialize (Callback As Object, Prefix As String)
    Target = Callback
    EventName = Prefix
End Sub

Sub Fire
    CallSub2(Target, EventName & "_Done", 7)
End Sub
