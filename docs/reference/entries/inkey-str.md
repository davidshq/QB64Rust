# INKEY$

`INKEY$` gives the next key waiting in the keyboard buffer, or `""` when none is. It does not wait, so a program calls
it in a loop.

## Syntax

<!-- begin generated: syntax -->
```text
INKEY$
```

From the built-in table (`tools\builtins\builtins.json`).
<!-- end generated -->

## Result

A STRING: `""`, one character, or two for a key with no character, the first being `CHR$(0)`.

## Behavior

With no key waiting `INKEY$` gives `""`.
<!-- src: language/screen-output "Functions that read the screen and the keyboard"; tests\reference\examples\inkey-str_1 -->

In a program whose strings are UTF-8 ([`$STRINGS`](meta-strings.md)), a typed character comes in one call as its
UTF-8 bytes, 1 to 4 of them: `é` gives 2 bytes, `東` and `€` 3. Every character the keyboard or an input method
produces arrives, not only those of code page 437. A key with no character still gives `CHR$(0)` and its
scancode. So test `ASC(k$) = 0` for such a key, not `LEN(k$) = 2`, which `é` matches too.
<!-- src: tests\sandbox\utf8_inkey -->

In a program whose strings are code page 437, a typed character code page 437 has comes as its byte, and any other
is not given at all, as in QB64pe.
<!-- src: tests\sandbox\screenprint_inkey; read: libqb\internal\c\libqb\src\keyboard.cpp:1444-1476 -->

`INKEY$` is written without parentheses.
<!-- src: language/screen-output "Functions that read the screen and the keyboard" -->

`_KEYCLEAR 1` empties its buffer.
<!-- src: language/keyboard "_KEYCLEAR" -->

## Errors

- `INKEY$()` with parentheses is a compile error.
  <!-- src: language/screen-output "Functions that read the screen and the keyboard" -->

## Availability

<!-- begin generated: availability -->
Supported. All 3 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

## Example

<!-- begin generated: example:inkey-str_1 -->
```qb64
k$ = INKEY$
PRINT "With no key waiting, INKEY$ gives a string of length"; LEN(k$)
END
```

Output:

```text
With no key waiting, INKEY$ gives a string of length 0 

Press any key to continue
```
<!-- end generated -->

## See also

[`_KEYHIT`](_keyhit.md), [`INPUT`](input.md), [`_KEYCLEAR`](_keyclear.md), [Key codes](../appendix-keys.md).
