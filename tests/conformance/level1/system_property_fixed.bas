Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' L1L10: Initial system properties the recorder fixes (docs/compatibility-testing.md,
    ' "Machine-dependent values"): -Duser.timezone=UTC and the en-US locale flags.
    ' Expected in the reference run: zone=UTC, language=en, country=US.
    ' The language and country are the formatting locale's, falling back to the base
    ' properties, as the recorder reads them to name the machine's locale: the run in the
    ' machine's locale then prints that locale's.
    ' Recording run 25 (B4J 10.70): zone=UTC, language=en, country=US
    ' (it and IT in the machine's locale, it-IT).
    ' FerroBASIC refuses this program today. See docs/open-questions.md, Level 1 library.
    Log("zone=" & GetSystemProperty("user.timezone", "none"))
    Dim Language As String = GetSystemProperty("user.language", "none")
    Log("language=" & GetSystemProperty("user.language.format", Language))
    Dim Country As String = GetSystemProperty("user.country", "none")
    Log("country=" & GetSystemProperty("user.country.format", Country))
End Sub
