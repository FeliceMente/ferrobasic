Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Recorded in run 25, as FerroBASIC prints it: which JDK texts do
    ' number-parse failures carry in
    ' LastException.Message? An empty String to a Long goes through
    ' Long.parseLong: JDK 19 gives kind=true, input=true ("For input
    ' string: \"\""), as FerroBASIC does meanwhile. An empty String to a
    ' Double goes through Double.parseDouble: JDK 19 gives kind=true,
    ' input=false, empty=true ("empty String"), as FerroBASIC does meanwhile;
    ' a bare NumberFormatException gives empty=false. An
    ' overflowing Long gives kind=true, input=true in both. Text with a
    ' space gives kind=true, input=true in both. The texts "null", "a",
    ' "[1, 2]", "true" and "java.lang.Object@<hash>" are already recorded
    ' (see docs/open-questions.md, JDK-generated exception messages).
    Dim QuotedInput As String = "For input string: " & QUOTE
    Dim Empty As Object = ""
    Try
        Dim n As Long = Empty
        Log("no exception")
    Catch
        Log("empty long kind=" & LastException.Message.StartsWith("java.lang.NumberFormatException"))
        Log("empty long input=" & LastException.Message.EndsWith(QuotedInput & QUOTE))
    End Try
    Try
        Dim d As Double = Empty
        Log("no exception")
    Catch
        Log("empty double kind=" & LastException.Message.StartsWith("java.lang.NumberFormatException"))
        Log("empty double input=" & LastException.Message.Contains("For input string"))
        Log("empty double empty=" & LastException.Message.Contains("empty String"))
    End Try
    Dim Big As Object = "9223372036854775808"
    Try
        Dim n As Long = Big
        Log("no exception")
    Catch
        Log("overflow kind=" & LastException.Message.StartsWith("java.lang.NumberFormatException"))
        Log("overflow input=" & LastException.Message.EndsWith(QuotedInput & "9223372036854775808" & QUOTE))
    End Try
    Dim Spaced As Object = "1 2"
    Try
        Dim d As Double = Spaced
        Log("no exception")
    Catch
        Log("spaced kind=" & LastException.Message.StartsWith("java.lang.NumberFormatException"))
        Log("spaced input=" & LastException.Message.EndsWith(QuotedInput & "1 2" & QUOTE))
    End Try
End Sub
