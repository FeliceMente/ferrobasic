B4J=true
Group=Default Group
ModulesStructureVersion=1
Type=Class
Version=10
@EndOfDesignText@
'Class module
Sub Class_Globals
    Private Timer1 As Timer
End Sub

Sub Initialize
    Timer1.Initialize("Timer1", 10)
    Timer1.Enabled = True
End Sub

Sub Timer1_Tick
    Log("person tick")
    StopTicking
    StopMessageLoop
End Sub

Sub StopTicking
    Timer1.Enabled = False
End Sub
