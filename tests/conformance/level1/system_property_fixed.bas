Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' L1L10: Initial system properties the recorder fixes (docs/compatibility-testing.md,
    ' "Machine-dependent values"): -Duser.timezone=UTC and the en-US locale flags.
    ' Expected: zone=UTC, language=en, country=US. A program reading the property before
    ' or after the runtime resolves the zone could see another spelling of it.
    ' FerroBASIC refuses this program today. See docs/open-questions.md, Level 1 library.
    Log("zone=" & GetSystemProperty("user.timezone", "none"))
    Log("language=" & GetSystemProperty("user.language", "none"))
    Log("country=" & GetSystemProperty("user.country", "none"))
End Sub
