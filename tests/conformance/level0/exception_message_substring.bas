Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' What text does B4J give a SubString2 or SubString past the end of a
    ' String in LastException.Message? Recording run 25 shows that
    ' SubString2(3, 99) of a 12-character String raises a
    ' StringIndexOutOfBoundsException whose text has none of "begin 3,",
    ' ", end 99," and ", length 12" (exception_message_index), the text of
    ' JDK 19's String.checkBoundsBeginEnd. Each catch logs the whole
    ' message, so the recording settles the wording whatever it is: perhaps
    ' the Preconditions text "Range [3, 99) out of bounds for length 12", or
    ' "String index out of range". FerroBASIC prints JDK 19's
    ' "begin 3, end 99, length 12" meanwhile (deviation D9).
    ' See docs/open-questions.md, JDK-generated exception messages.
    Dim s As String = "Hello, World"
    Try
        Log(s.SubString2(3, 99))
        Log("no exception")
    Catch
        Log("message=" & LastException.Message)
    End Try
    ' SubString(15) of the same String: JDK 19's substring(15) goes through
    ' the same check, with end 12; JDK 8's text names the length -3
    ' ("String index out of range: -3").
    Try
        Log(s.SubString(15))
        Log("no exception")
    Catch
        Log("one message=" & LastException.Message)
    End Try
End Sub
