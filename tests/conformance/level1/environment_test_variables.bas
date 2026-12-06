Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' L1L10: The two names the recorder controls (docs/compatibility-testing.md,
    ' "Machine-dependent values"): it sets FERRO_TEST_ENV=b4x and removes FERRO_TEST_UNSET.
    ' Expected: set=b4x, then unset=fallback (the default replaces a missing variable),
    ' then empty= (an empty default). A value other than fallback for unset would mean the
    ' name was not removed, or that the default is not used.
    ' Recording run 25 (B4J 10.70): set=b4x, unset=fallback, empty=.
    ' FerroBASIC refuses this program today. See docs/open-questions.md, Level 1 library.
    Log("set=" & GetEnvironmentVariable("FERRO_TEST_ENV", "fallback"))
    Log("unset=" & GetEnvironmentVariable("FERRO_TEST_UNSET", "fallback"))
    Log("empty=" & GetEnvironmentVariable("FERRO_TEST_UNSET", ""))
End Sub
