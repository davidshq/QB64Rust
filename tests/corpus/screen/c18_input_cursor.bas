' A state taken at the prompt of an INPUT shows its text cursor on. The keys file's prompt waits for the program's
' announcement and then for its next read of a key (tools/screen/README.md); INPUT turns the cursor on before that
' read. Taken at the announcement alone, the state came before the cursor in a page of the wasm target (found
' 2026-11-28 by Civil War Strategy's Hall of Fame question, which this copies).
CLS
LOCATE 12, 1
PRINT "What is name of Union commander";
DEF SEG = 0: POKE 1264, (PEEK(1264) + 1) AND 255: DEF SEG
INPUT a$
PRINT "got "; a$
SYSTEM
