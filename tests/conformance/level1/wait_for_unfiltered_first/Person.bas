B4J=true
Group=Default Group
ModulesStructureVersion=1
Type=Class
Version=10
@EndOfDesignText@
'Class module
Sub Class_Globals
    Private Caller As Object
End Sub

Sub Initialize (Target As Object)
    Caller = Target
End Sub

Sub Fire
    CallSub2(Caller, "E", 1)
End Sub
