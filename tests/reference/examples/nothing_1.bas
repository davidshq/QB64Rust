$EXTENSIONS:REFTYPES, DIMINIT

REF TYPE Pane
    title AS STRING
    parent AS Pane OR NOTHING
END TYPE

DIM root AS Pane = NEW Pane(title = "Desktop")
DIM box AS Pane = NEW Pane(title = "Dialog", parent = root)
PRINT root.parent = NOTHING

DIM w AS Pane OR NOTHING = NEW Pane(title = "Button", parent = box)
DO WHILE w <> NOTHING
    PRINT w.title
    w = w.parent
LOOP
END
