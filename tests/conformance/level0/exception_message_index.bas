Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Recording run 25: which JDK texts do index-out-of-range errors carry in
    ' LastException.Message? An array index past the end raises
    ' ArrayIndexOutOfBoundsException: JDK 19's VM text gives kind=true,
    ' index=true, length=true; a bare AIOOBE gives kind=true, index=false,
    ' length=false. FerroBASIC meanwhile prints the VM text for arrays.
    ' See docs/open-questions.md, JDK-generated exception messages.
    Dim A(3) As Int
    Try
        Log(A(5))
        Log("no exception")
    Catch
        Log("array kind=" & LastException.Message.StartsWith("java.lang.ArrayIndexOutOfBoundsException"))
        Log("array index=" & LastException.Message.Contains("Index 5 out of bounds"))
        Log("array length=" & LastException.Message.EndsWith(" length 3"))
    End Try
    ' A List.Get past the end raises IndexOutOfBoundsException; its text is
    ' already recorded (exception_printing: "Index 3 out of bounds for
    ' length 0"). This case checks the fields for a nonempty list.
    ' JDK 19's ArrayList.get gives kind=true, index=true, length=true, as
    ' FerroBASIC does meanwhile.
    Dim L As List
    L.Initialize
    L.Add(1)
    Try
        Log(L.Get(5))
        Log("no exception")
    Catch
        Log("list kind=" & LastException.Message.StartsWith("java.lang.IndexOutOfBoundsException"))
        Log("list index=" & LastException.Message.Contains("Index 5 out of bounds"))
        Log("list length=" & LastException.Message.EndsWith(" length 1"))
    End Try
    ' A CharAt past the end raises StringIndexOutOfBoundsException: JDK 19's
    ' checkIndex gives kind=true, index=true, length=true ("Index 15 out of
    ' bounds for length 12"), as FerroBASIC does meanwhile; the wording
    ' differs from SubString2's "begin, end, length" text. The bad index 15
    ' differs from the length 12, and index= matches the whole index field,
    ' so the predicates check both values and reject a longer index's text.
    Dim s As String = "Hello, World"
    Try
        Log(s.CharAt(15))
        Log("no exception")
    Catch
        Log("charat kind=" & LastException.Message.StartsWith("java.lang.StringIndexOutOfBoundsException"))
        Log("charat index=" & LastException.Message.Contains("Index 15 out of bounds"))
        Log("charat length=" & LastException.Message.EndsWith(" length 12"))
    End Try
    ' A SubString2 past the end raises StringIndexOutOfBoundsException:
    ' JDK 19's checkBoundsBeginEnd gives kind=true, begin=true, end=true,
    ' length=true, as FerroBASIC does meanwhile.
    Try
        Log(s.SubString2(3, 99))
        Log("no exception")
    Catch
        Log("substring kind=" & LastException.Message.StartsWith("java.lang.StringIndexOutOfBoundsException"))
        Log("substring begin=" & LastException.Message.Contains("begin 3,"))
        Log("substring end=" & LastException.Message.Contains(", end 99,"))
        Log("substring length=" & LastException.Message.EndsWith(", length 12"))
    End Try
End Sub
