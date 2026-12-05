B4J=true
Group=Default Group
ModulesStructureVersion=1
Type=Class
Version=10
@EndOfDesignText@
'Class module
Sub Class_Globals
    Dim I As Int
    Dim Total As Int
    For I = 1 To 3
        Total = Total + I
    Next
End Sub

Sub Initialize
    Log(Total)
End Sub
