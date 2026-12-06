# Code page 437

<!-- Written by tools/reference/reference.py render; do not edit. -->

The 256 characters of code page 437, the character set of the IBM PC that `CHR$` and `ASC` number. Each
cell gives the character and its Unicode number in hexadecimal; the byte is the row's number plus the
column's. The table is what [`_MAPUNICODE`](entries/_mapunicode.md) gives for each byte before a program
changes it, from the output of `verification/v82_p1_mapunicode_table`, recorded with QB64pe and compared with
QB64Rust. A font loaded with `_LOADFONT` draws each byte as the Unicode character of this table (libqb's
`codepage437_to_unicode16`, which `_MAPUNICODE` reads and changes).

| | +0 | +1 | +2 | +3 | +4 | +5 | +6 | +7 | +8 | +9 | +10 | +11 | +12 | +13 | +14 | +15 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| **0** | NUL<br>0000 | ☺<br>263A | ☻<br>263B | ♥<br>2665 | ♦<br>2666 | ♣<br>2663 | ♠<br>2660 | •<br>2022 | ◘<br>25D8 | ○<br>25CB | ◙<br>25D9 | ♂<br>2642 | ♀<br>2640 | ♪<br>266A | ♫<br>266B | ☼<br>263C |
| **16** | ►<br>25BA | ◄<br>25C4 | ↕<br>2195 | ‼<br>203C | ¶<br>00B6 | §<br>00A7 | ▬<br>25AC | ↨<br>21A8 | ↑<br>2191 | ↓<br>2193 | →<br>2192 | ←<br>2190 | ∟<br>221F | ↔<br>2194 | ▲<br>25B2 | ▼<br>25BC |
| **32** | space<br>0020 | !<br>0021 | "<br>0022 | #<br>0023 | $<br>0024 | %<br>0025 | &amp;<br>0026 | '<br>0027 | (<br>0028 | )<br>0029 | &#42;<br>002A | +<br>002B | ,<br>002C | -<br>002D | .<br>002E | /<br>002F |
| **48** | 0<br>0030 | 1<br>0031 | 2<br>0032 | 3<br>0033 | 4<br>0034 | 5<br>0035 | 6<br>0036 | 7<br>0037 | 8<br>0038 | 9<br>0039 | :<br>003A | ;<br>003B | &lt;<br>003C | =<br>003D | &gt;<br>003E | ?<br>003F |
| **64** | @<br>0040 | A<br>0041 | B<br>0042 | C<br>0043 | D<br>0044 | E<br>0045 | F<br>0046 | G<br>0047 | H<br>0048 | I<br>0049 | J<br>004A | K<br>004B | L<br>004C | M<br>004D | N<br>004E | O<br>004F |
| **80** | P<br>0050 | Q<br>0051 | R<br>0052 | S<br>0053 | T<br>0054 | U<br>0055 | V<br>0056 | W<br>0057 | X<br>0058 | Y<br>0059 | Z<br>005A | &#91;<br>005B | &#92;<br>005C | &#93;<br>005D | ^<br>005E | &#95;<br>005F |
| **96** | &#96;<br>0060 | a<br>0061 | b<br>0062 | c<br>0063 | d<br>0064 | e<br>0065 | f<br>0066 | g<br>0067 | h<br>0068 | i<br>0069 | j<br>006A | k<br>006B | l<br>006C | m<br>006D | n<br>006E | o<br>006F |
| **112** | p<br>0070 | q<br>0071 | r<br>0072 | s<br>0073 | t<br>0074 | u<br>0075 | v<br>0076 | w<br>0077 | x<br>0078 | y<br>0079 | z<br>007A | {<br>007B | &#124;<br>007C | }<br>007D | ~<br>007E | ⌂<br>2302 |
| **128** | Ç<br>00C7 | ü<br>00FC | é<br>00E9 | â<br>00E2 | ä<br>00E4 | à<br>00E0 | å<br>00E5 | ç<br>00E7 | ê<br>00EA | ë<br>00EB | è<br>00E8 | ï<br>00EF | î<br>00EE | ì<br>00EC | Ä<br>00C4 | Å<br>00C5 |
| **144** | É<br>00C9 | æ<br>00E6 | Æ<br>00C6 | ô<br>00F4 | ö<br>00F6 | ò<br>00F2 | û<br>00FB | ù<br>00F9 | ÿ<br>00FF | Ö<br>00D6 | Ü<br>00DC | ¢<br>00A2 | £<br>00A3 | ¥<br>00A5 | ₧<br>20A7 | ƒ<br>0192 |
| **160** | á<br>00E1 | í<br>00ED | ó<br>00F3 | ú<br>00FA | ñ<br>00F1 | Ñ<br>00D1 | ª<br>00AA | º<br>00BA | ¿<br>00BF | ⌐<br>2310 | ¬<br>00AC | ½<br>00BD | ¼<br>00BC | ¡<br>00A1 | «<br>00AB | »<br>00BB |
| **176** | ░<br>2591 | ▒<br>2592 | ▓<br>2593 | │<br>2502 | ┤<br>2524 | ╡<br>2561 | ╢<br>2562 | ╖<br>2556 | ╕<br>2555 | ╣<br>2563 | ║<br>2551 | ╗<br>2557 | ╝<br>255D | ╜<br>255C | ╛<br>255B | ┐<br>2510 |
| **192** | └<br>2514 | ┴<br>2534 | ┬<br>252C | ├<br>251C | ─<br>2500 | ┼<br>253C | ╞<br>255E | ╟<br>255F | ╚<br>255A | ╔<br>2554 | ╩<br>2569 | ╦<br>2566 | ╠<br>2560 | ═<br>2550 | ╬<br>256C | ╧<br>2567 |
| **208** | ╨<br>2568 | ╤<br>2564 | ╥<br>2565 | ╙<br>2559 | ╘<br>2558 | ╒<br>2552 | ╓<br>2553 | ╫<br>256B | ╪<br>256A | ┘<br>2518 | ┌<br>250C | █<br>2588 | ▄<br>2584 | ▌<br>258C | ▐<br>2590 | ▀<br>2580 |
| **224** | α<br>03B1 | ß<br>00DF | Γ<br>0393 | π<br>03C0 | Σ<br>03A3 | σ<br>03C3 | µ<br>00B5 | τ<br>03C4 | Φ<br>03A6 | Θ<br>0398 | Ω<br>03A9 | δ<br>03B4 | ∞<br>221E | φ<br>03C6 | ε<br>03B5 | ∩<br>2229 |
| **240** | ≡<br>2261 | ±<br>00B1 | ≥<br>2265 | ≤<br>2264 | ⌠<br>2320 | ⌡<br>2321 | ÷<br>00F7 | ≈<br>2248 | °<br>00B0 | ∙<br>2219 | ·<br>00B7 | √<br>221A | ⁿ<br>207F | ²<br>00B2 | ■<br>25A0 | NBSP<br>00A0 |
