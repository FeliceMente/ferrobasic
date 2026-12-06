Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' Which JDK texts do index-out-of-range errors carry in
    ' LastException.Message? Recording run 25 prints true for every line but
    ' the last three: SubString2's text has none of JDK 19's "begin 3,",
    ' ", end 99," and ", length 12", which FerroBASIC knowingly prints
    ' (deviation D9). An array index past the end raises
    ' ArrayIndexOutOfBoundsException: JDK 19's VM text gives kind=true,
    ' index=true, length=true; a bare AIOOBE gives kind=true, index=false,
    ' length=false. See docs/deviations.md, D9.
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
    ' FerroBASIC does.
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
    ' bounds for length 12"), as FerroBASIC does; the wording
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
    ' JDK 19's checkBoundsBeginEnd would give kind=true and the rest true,
    ' as FerroBASIC prints; B4J gives kind=true and the rest false.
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
