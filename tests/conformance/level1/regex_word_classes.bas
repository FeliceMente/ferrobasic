Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' L1L11: do B4J's character classes follow JDK 19's java.util.regex?
    ' JDK 19: \w, \d and \s are ASCII without UNICODE_CHARACTER_CLASS, \s
    ' includes VT (Chr(11)), \p{L} is any letter, && intersects, and \b
    ' only sees ASCII word characters. It prints w=true w-accent=false
    ' d-arabic=false s-vt=true L-accent=true and=true and-vowel=false
    ' neg=false dash=true b-accent=false. A Unicode-aware \w, \d or \b
    ' would print true for w-accent, d-arabic or b-accent.
    ' FerroBASIC implements JDK 19's rules. See docs/open-questions.md, Level 1 library.
    Log("w=" & Regex.IsMatch("\w+", "abc_123"))
    Log("w-accent=" & Regex.IsMatch("\w", "é"))
    Log("d-arabic=" & Regex.IsMatch("\d", Chr(0x0663)))
    Log("s-vt=" & Regex.IsMatch("\s", Chr(11)))
    Log("L-accent=" & Regex.IsMatch("\p{L}", "é"))
    Log("and=" & Regex.IsMatch("[a-z&&[^aeiou]]+", "xyz"))
    Log("and-vowel=" & Regex.IsMatch("[a-z&&[^aeiou]]+", "xaz"))
    Log("neg=" & Regex.IsMatch("[^abc]", "b"))
    Log("dash=" & Regex.IsMatch("[\w-]+", "a-b"))
    Log("b-accent=" & Regex.IsMatch(".\bé", " é"))
End Sub
