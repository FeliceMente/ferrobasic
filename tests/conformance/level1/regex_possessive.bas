Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' L1L11: do B4J's possessive quantifiers and atomic groups give back?
    ' JDK 19: never; a lazy quantifier takes as little as it can. It prints
    ' plus=false star=true counted=true dotstar=false optional=false
    ' atomic=false lazy=a.
    ' FerroBASIC implements JDK 19's rules. See docs/open-questions.md, Level 1 library.
    Log("plus=" & Regex.IsMatch("a++a", "aaa"))
    Log("star=" & Regex.IsMatch("a*+b", "aab"))
    Log("counted=" & Regex.IsMatch("a{1,3}+a", "aaaa"))
    Log("dotstar=" & Regex.IsMatch(".*+x", "abx"))
    Log("optional=" & Regex.IsMatch("[ab]?+b", "b"))
    Log("atomic=" & Regex.IsMatch("(?>a|ab)c", "abc"))
    Dim m As Matcher = Regex.Matcher("a+?", "aaa")
    m.Find
    Log("lazy=" & m.Match)
End Sub
