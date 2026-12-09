# _BLINK

`_BLINK OFF` makes the text colors 16 to 31 bright backgrounds instead of blinking, and `_BLINK ON` makes them blink
again. The function `_BLINK` gives -1 while they blink.

## Syntax

```text
_BLINK {ON|OFF}
value = _BLINK
```

## Behavior

After `_BLINK OFF` the function gives 0, and after `_BLINK ON` -1.
<!-- src: language/screen-output "_BLINK and the function _DISPLAY"; tests\reference\examples\_blink_1 -->

In `SCREEN 0` after `_BLINK OFF`, `COLOR` also takes a background of 8 to 15 as a bright background:
`COLOR 7, 12` gives light red behind the text.
<!-- src: D-093; verification\v87_a1_blink_off_bright_background -->

## Errors

- A form QB64pe rejects is a compile error, for example:
  - `_BLINK ON, OFF`: "this `_BLINK` statement matches none of its forms".
  - `_BLINK`: "this `_BLINK` statement matches none of its forms".
  - `_BLINK 1`: "this `_BLINK` statement matches none of its forms".
  <!-- src: language/screen-output "_BLINK and the function _DISPLAY"; verification\v58_x106_blink_on_off; verification\v58_x50_blink_bare_stmt; verification\v58_x51_blink_number -->

## Differences

From QB64pe: there `COLOR 7, 12` gives background 4 even after `_BLINK OFF`. QB64Rust follows later QB64pe
(`DIVERGENCES-QB64PE.md` D-093).
<!-- src: D-093; verification\v87_a1_blink_off_bright_background -->

## Availability

<!-- begin generated: availability -->
Supported. All 4 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

## Example

<!-- begin generated: example:_blink_1 -->
```qb64
img& = _NEWIMAGE(80, 25, 0)
_DEST img&
_BLINK OFF
whenOff = _BLINK
_BLINK ON
whenOn = _BLINK
_DEST _CONSOLE
PRINT "_BLINK after OFF:"; whenOff; "and after ON:"; whenOn
END
```

Output:

```text
_BLINK after OFF: 0 and after ON:-1 

Press any key to continue
```
<!-- end generated -->

## See also

[`COLOR`](color.md).
