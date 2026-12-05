Sub Process_Globals
End Sub

Sub AppStart (Args() As String)
    ' L1L10: Do environment names match case-insensitively on the recording machine
    ' (Windows)? The recorder sets FERRO_TEST_ENV=b4x (docs/compatibility-testing.md,
    ' "Machine-dependent values"). Case-insensitive names print lower=true and mixed=true;
    ' case-sensitive names print false for both.
    ' FerroBASIC refuses this program today. See docs/open-questions.md, Level 1 library.
    Log("lower=" & (GetEnvironmentVariable("ferro_test_env", "") = "b4x"))
    Log("mixed=" & (GetEnvironmentVariable("Ferro_Test_Env", "") = "b4x"))
End Sub
