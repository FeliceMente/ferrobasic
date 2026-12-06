Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' What text does B4J give a SubString2 or SubString past the end of a
    ' String in LastException.Message? Recording run 25 shows that
    ' SubString2(3, 99) of a 12-character String raises a
    ' StringIndexOutOfBoundsException whose text has none of "begin 3,",
    ' ", end 99," and ", length 12" (exception_message_index), the text of
    ' JDK 19's String.checkBoundsBeginEnd. Each line below asks for one
    ' candidate: range= the Preconditions text "Range [3, 99) out of bounds
    ' for length 12", old= "String index out of range", detail= any text
    ' after the class name; the numbers= lines show which values it names.
    ' FerroBASIC prints begin=true meanwhile (deviation D9).
    ' See docs/open-questions.md, JDK-generated exception messages.
    Dim s As String = "Hello, World"
    Try
        Log(s.SubString2(3, 99))
        Log("no exception")
    Catch
        Log("kind=" & LastException.Message.StartsWith("java.lang.StringIndexOutOfBoundsException"))
        Log("detail=" & LastException.Message.Contains(": "))
        Log("range=" & LastException.Message.Contains("Range [3, 99) out of bounds for length 12"))
        Log("old=" & LastException.Message.Contains("String index out of range"))
        Log("begin=" & LastException.Message.Contains("begin 3"))
        Log("numbers 3=" & LastException.Message.Contains("3") & " 99=" & LastException.Message.Contains("99") & " 12=" & LastException.Message.Contains("12"))
    End Try
    ' SubString(15) of the same String: JDK 19's substring(15) goes through
    ' the same check, with end 12; JDK 8's text names the length -3
    ' ("String index out of range: -3").
    Try
        Log(s.SubString(15))
        Log("no exception")
    Catch
        Log("one kind=" & LastException.Message.StartsWith("java.lang.StringIndexOutOfBoundsException"))
        Log("one detail=" & LastException.Message.Contains(": "))
        Log("one range=" & LastException.Message.Contains("Range [15, 12) out of bounds for length 12"))
        Log("one old=" & LastException.Message.Contains("String index out of range"))
        Log("one begin=" & LastException.Message.Contains("begin 15"))
        Log("one numbers 15=" & LastException.Message.Contains("15") & " -3=" & LastException.Message.Contains("-3"))
    End Try
End Sub
