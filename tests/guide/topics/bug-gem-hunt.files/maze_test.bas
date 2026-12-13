' Tests of the module Maze: where the player starts, a wall, the shut door, and a gem picked up.
IMPORT Maze

SUB TestLoadFindsThePlayer
    Maze.Load(1)
    AssertEqualInt(2, Maze.player.row, "row")
    AssertEqualInt(2, Maze.player.col, "column")
    AssertEqualInt(0, Maze.player.moves, "moves")
    AssertEqualInt(4, Maze.gemsLeft, "gems")
END SUB

SUB TestAWallStopsThePlayer
    Maze.Load(1)
    Maze.Move(Maze.Direction.Up)
    AssertEqualInt(2, Maze.player.row, "row")
    AssertEqualInt(0, Maze.player.moves, "a move into a wall is not counted")
END SUB

SUB TestAWallAboveStopsThePlayer
    DIM n AS INTEGER
    Maze.Load(1)
    FOR n = 1 TO 4
        Maze.Move(Maze.Direction.Down)
    NEXT
    Maze.Move(Maze.Direction.Right)
    Maze.Move(Maze.Direction.Right)
    AssertEqualInt(6, Maze.player.row, "row before")
    AssertEqualInt(4, Maze.player.col, "column before")
    Maze.Move(Maze.Direction.Up)
    AssertEqualInt(6, Maze.player.row, "the wall at row 5, column 4 stops the player")
END SUB

SUB TestTheDoorIsShutWhileGemsAreLeft
    Maze.Load(1)
    AssertFalse(Maze.CanWalk(9, 14), "the door")
END SUB

SUB TestAGemIsPickedUp
    DIM n AS INTEGER
    Maze.Load(1)
    FOR n = 1 TO 4
        Maze.Move(Maze.Direction.Right)
    NEXT
    Maze.Move(Maze.Direction.Down)
    Maze.Move(Maze.Direction.Down)
    Maze.Move(Maze.Direction.Left)
    Maze.Move(Maze.Direction.Left)
    AssertEqualInt(8, Maze.player.moves, "moves")
    AssertEqualInt(3, Maze.gemsLeft, "gems")
    AssertEqualStr(".", Maze.TileAt$(4, 4), "the gem's tile")
END SUB
