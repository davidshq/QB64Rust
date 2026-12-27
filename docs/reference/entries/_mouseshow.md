# _MOUSESHOW

`_MOUSESHOW` shows the mouse cursor over the program's window, with an optional shape. `_MOUSEHIDE` hides it, and
`_MOUSEHIDE _DISABLE` also holds it in the window.

## Syntax

<!-- begin generated: syntax -->
```text
_MOUSEHIDE [_DISABLE]
_MOUSESHOW [cursorShape$]
```

From the built-in table (`tools\builtins\builtins.json`).
<!-- end generated -->

## Behavior

`_MOUSESHOW` takes a shape's name, in any case: `"DEFAULT"` or `"ARROW"`, `"LINK"`, `"TEXT"`, `"CROSSHAIR"`,
`"VERTICAL"`, `"HORIZONTAL"`, `"TOPLEFT_BOTTOMRIGHT"`, `"TOPRIGHT_BOTTOMLEFT"`, `"WAIT"` or `"CYCLE"`, and a few other
names libqb takes.
<!-- src: read: libqb\internal\c\libqb\src\mouse.cpp:87-129 -->

With no style it shows the cursor in the shape it had.
<!-- src: read: libqb\internal\c\libqb\src\mouse.cpp:93-98; D-116 -->

The cursor is outside the screen's state, so the tests run these statements but do not compare their effect. A program
goes on after them as QB64pe's does.
<!-- src: language/mouse "Mouse built-ins that no test runs"; tests\corpus\screen\w01_window_builtins -->

In a `$CONSOLE:ONLY` program they do nothing.
<!-- src: verification\v92_a3_mouse_words; read: libqb\internal\c\libqb\src\mouse.cpp:78-129 -->

## Errors

- Another shape's name raises error 5 in a program with a window, and a hidden cursor stays hidden.
  <!-- src: read: libqb\internal\c\libqb\src\mouse.cpp:123-126; D-116 -->
- `_MOUSESHOW "a", "b"` and `_MOUSEHIDE _SHOW` are compile errors.
  <!-- src: verification\v26_x81_mouseshow_two; verification\v26_x83_mousehide_word -->

## Differences

From QB64pe 4.7.0: there `"TOPLEFT_BOTTOMRIGHT"` and `"TOPRIGHT_BOTTOMLEFT"` show each other's cursor, `_MOUSESHOW` with
no style sets the arrow again, and an unknown name shows the cursor before the error (`DIVERGENCES-QB64PE.md` D-116).
<!-- src: D-116 -->

## Availability

<!-- begin generated: availability -->
Supported. All 11 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

<!-- probe: _MOUSESHOW : _MOUSESHOW "CROSSHAIR" : _MOUSEHIDE : _MOUSEHIDE _DISABLE -->

## See also

[`_MOUSEHIDDEN`](_mousehidden.md), [`_MOUSEDISABLED`](_mousedisabled.md), [`_MOUSECURSOR`](_mousecursor.md).
