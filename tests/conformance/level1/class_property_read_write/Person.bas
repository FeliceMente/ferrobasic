B4J=true
Group=Default Group
ModulesStructureVersion=1
Type=Class
Version=10
@EndOfDesignText@
'Class module
Sub Class_Globals
    Private Stored As String = "initial"
End Sub

Sub Initialize
End Sub

Sub getText As String
    Return Stored
End Sub

Sub setText (Value As String)
    Stored = Value
End Sub
