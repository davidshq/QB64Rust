# _MIDISOUNDBANK

`_MIDISOUNDBANK file$` sets the sound bank that MIDI sounds opened later play with.

## Syntax

<!-- begin generated: syntax -->
```text
_MIDISOUNDBANK fileName$[, capabilities$]
```

From the built-in table (`tools\builtins\builtins.json`).
<!-- end generated -->

## Behavior

The bank is a file, or a string with `"memory"` and the bank's format as the second argument. The empty name sets the
default bank.
<!-- src: language/sound "MIDI sound banks"; tests\corpus\slice\s129_sound_files_raw_midi -->

A file that is not there leaves the bank as it was, with no error.
<!-- src: language/sound "MIDI sound banks"; tests\corpus\slice\s129_sound_files_raw_midi; tests\reference\examples\_midisoundbank_1 -->

A file's format comes from its extension, in any letter case:
- `.ad`, `.opl`, `.op2`, `.tmb` and `.wopl`: banks of FM instruments, played by an FM synthesizer;
  <!-- src: read: libqb\internal\c\parts\audio\extras\foo_midi\InstrumentBankManager.cpp:16-24 -->
- `.sf2`: a SoundFont;
  <!-- src: read: libqb\internal\c\parts\audio\extras\foo_midi\InstrumentBankManager.cpp:24-29 -->
- `.sf3` and `.sfo`: a compressed SoundFont;
  <!-- src: read: libqb\internal\c\parts\audio\extras\foo_midi\InstrumentBankManager.cpp:29-34 -->
- on Windows, `.dll`: a VST instrument.
  <!-- src: read: libqb\internal\c\parts\audio\extras\foo_midi\InstrumentBankManager.cpp:35-42 -->

A file with any other extension is ignored, with no error, and the bank stays as it was. From memory, the second
argument names the format with one of the words `WOPL`, `OP2`, `TMB`, `OPL`, `SF2`, `SF3`, `SFO` and `AD` beside
`MEMORY`, in any case. With none of them the bank stays as it was. The default bank, set by the empty name, is an
FM bank built into the program.
<!-- src: read: libqb\internal\c\parts\audio\audio.cpp:3672-3743; read: libqb\internal\c\parts\audio\extras\foo_midi\InstrumentBankManager.cpp:16-46; read: libqb\internal\c\parts\audio\extras\foo_midi\InstrumentBankManager.cpp:332-339 -->

A MIDI file of one second, opened from memory with `_SNDOPEN`, has a `_SNDLEN` of 1.
<!-- src: language/sound "Opening a sound"; tests\corpus\slice\s129_sound_files_raw_midi -->

## Errors

- A form QB64pe rejects is a compile error, for example:
  - `_MIDISOUNDBANK`: "this `_MIDISOUNDBANK` statement matches none of its forms".
  - `_MIDISOUNDBANK 1`: "argument 1 of `_MIDISOUNDBANK` needs a string".
  - `_MIDISOUNDBANK t, t, t`: "this `_MIDISOUNDBANK` statement matches none of its forms".
  <!-- src: language/sound "Forms of the sound handle statements"; verification\v39_x19_midisoundbank_none; verification\v39_x20_midisoundbank_number; verification\v39_x64_midisoundbank_three -->

## Availability

<!-- begin generated: availability -->
Supported. All 6 programs that use it compile (call-site programs, examples and probes).
<!-- end generated -->

## Example

<!-- begin generated: example:_midisoundbank_1 -->
```qb64
_MIDISOUNDBANK "no such bank.sf2"
PRINT "A bank that is not there, ERR is"; ERR
_MIDISOUNDBANK ""
PRINT "The default bank again, ERR is"; ERR
END
```

Output:

```text
A bank that is not there, ERR is 0 
The default bank again, ERR is 0 

Press any key to continue
```
<!-- end generated -->

## See also

[`_SNDOPEN`](_sndopen.md), [`$MIDISOUNDFONT`](meta-midisoundfont.md).
