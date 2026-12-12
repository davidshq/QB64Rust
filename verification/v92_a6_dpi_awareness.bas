$CONSOLE:ONLY
' Verification (OpenSpec change console-without-window, design D6): the DPI awareness of a program with no
' window. On Windows the window code's start-up (GLFW's) makes the process per-monitor aware, version 2, also in
' a console program. Prints the awareness (2 is per-monitor) and whether the context is per-monitor version 2
' (DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, -4). Windows only.
DECLARE DYNAMIC LIBRARY "user32"
    FUNCTION GetThreadDpiAwarenessContext%& ()
    FUNCTION GetAwarenessFromDpiAwarenessContext& (BYVAL context AS _OFFSET)
    FUNCTION AreDpiAwarenessContextsEqual& (BYVAL a AS _OFFSET, BYVAL b AS _OFFSET)
END DECLARE
c%& = GetThreadDpiAwarenessContext%&
PRINT GetAwarenessFromDpiAwarenessContext&(c%&)
PRINT AreDpiAwarenessContextsEqual&(c%&, -4) <> 0
SYSTEM
