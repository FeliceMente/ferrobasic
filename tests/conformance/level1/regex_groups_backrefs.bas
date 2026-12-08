Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' L1L11: what do B4J's Matcher groups and back references return?
    ' JDK 19: a group that did not take part is null with start -1; a
    ' repeated group keeps its last iteration; an empty match is an empty
    ' string; GroupCount needs no Find; a back reference repeats the
    ' text. It prints alt=a|null|-1 last=a empty=[]/0 count=2 backref=cc
    ' swap=world hello named=<42>.
    ' FerroBASIC implements JDK 19's rules. See docs/open-questions.md, Level 1 library.
    Dim m As Matcher = Regex.Matcher("(a)|(b)", "a")
    m.Find
    Log("alt=" & m.Group(1) & "|" & m.Group(2) & "|" & m.GetStart(2))
    m = Regex.Matcher("(a|b)*", "abba")
    m.Find
    Log("last=" & m.Group(1))
    m = Regex.Matcher("(a*)+", "b")
    m.Find
    Log("empty=[" & m.Group(1) & "]/" & m.GetEnd(1))
    m = Regex.Matcher("(a)(?:b)(c)", "x")
    Log("count=" & m.GroupCount)
    m = Regex.Matcher("(\w)\1", "abccd")
    m.Find
    Log("backref=" & m.Match)
    Log("swap=" & Regex.Replace("(\w+) (\w+)", "hello world", "$2 $1"))
    Log("named=" & Regex.Replace("(?<y>\d+)", "42", "<${y}>"))
End Sub
