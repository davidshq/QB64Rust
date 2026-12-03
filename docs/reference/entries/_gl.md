# SUB _GL

A SUB named `_GL` is the program's OpenGL routine: the runtime calls it once a frame while the window is shown, and
inside it the program calls OpenGL through `_gl…` routines and `_GL_…` constants.

## Syntax

```text
SUB _GL [STATIC]
    ...
END SUB
```

## Behavior

The runtime calls `SUB _GL` once a frame while the program's window is shown, at the layer `_GLRENDER` sets, and the
program is built with the runtime's OpenGL part.
<!-- src: language/opengl "SUB _GL"; verification\v59_a1_plain; verification\v59_h1_behind -->

In a program whose window is never shown (`$SCREENHIDE`, `$CONSOLE:ONLY`) the SUB is never called.
<!-- src: language/opengl "SUB _GL without a shown window"; verification\v59_a5_console_only; verification\v59_a6_screenhide; tests\reference\examples\_gl_1 -->

With `SUB _GL` in the program, each OpenGL constant `GL_…` of QB64pe's `gl.h` is `_GL_…`, an `_INTEGER64`, and each
routine `gl…` is `_gl…`, a SUB or a FUNCTION by its result. `_gluPerspective` is there too. The constants stand
wherever a constant may, but not in a `CONST`.
<!-- src: language/opengl "The OpenGL names"; tests\reference\examples\_gl_1 -->

Every argument of a routine is passed by value, converted to the routine's type as the table below gives it; a pointer
is an `_OFFSET`. `_glGetString` returns a STRING.
<!-- src: language/opengl "The arguments of an OpenGL routine" -->

What a program reads back from OpenGL inside the SUB, where it does not depend on the driver (a cleared color through
`_glReadPixels`, the viewport, `_glIsEnabled`, `_glGetError`), is what QB64pe's program reads.
<!-- src: language/opengl "Reading OpenGL back" -->

`DECLARE SUB _GL ()` is accepted and changes nothing.
<!-- src: language/opengl "SUB _GL"; verification\v59_x34_declare_sub_gl -->

## Errors

- A call of the SUB (`_GL`, `CALL _GL`, also inside itself) is the compile error "Cannot call SUB _GL directly". `SUB
  _GL` with a parameter, `FUNCTION _GL` and a second `SUB _GL` are "Invalid name"; `SUB _GL$` is "Type symbols after
  a SUB name are invalid".
  <!-- src: language/opengl "The forms of SUB _GL the old compiler rejects"; verification\v59_x35_sub_gl_suffix -->
- In a program without `SUB _GL` the OpenGL names do not exist: a statement is "Syntax error", a function or a
  constant "Invalid variable name".
  <!-- src: language/opengl "The OpenGL names where they do not exist" -->
- The wrong number of arguments, or a string where a number goes, is a compile error.
  <!-- src: language/opengl "The arguments of an OpenGL routine"; verification\v59_x36_flush_empty_parens; verification\v59_x38_viewport_omitted -->
- A routine with an argument, or `_glGetString`, called while `SUB _GL` is not running raises error 270, and `END` or
  `SYSTEM` inside the SUB raises error 271. Both end the program, whatever `ON ERROR` says. `_glFlush`,
  `_glGetError` and `_gluPerspective` raise nothing there.
  <!-- src: language/opengl "The errors of OpenGL out of place"; verification\v59_f2_viewport_unhandled; verification\v59_f3_system_unhandled; verification\v59_f6_no_helper -->

## Differences

`STOP` inside `SUB _GL` ends the program with error 271, as `END` and `SYSTEM` do there; QB64pe's program hangs.
<!-- src: language/opengl "STOP inside SUB _GL"; D-036 -->

## The OpenGL routines

<!-- begin generated: opengl -->
337 routines and 585 constants, from `crates/sema/src/gl_table.rs` (QB64pe's copy of `gl.h`). Each constant `_GL_…` is an `_INTEGER64`. Every argument is passed by value; a pointer is an `_OFFSET`.

Each routine links to its page in Microsoft's Windows OpenGL reference. What it does is written in `tools/reference/gl_summaries.toml`.

| Routine | What it does | Result | Arguments | Outside `SUB _GL` |
|---|---|---|---|---|
| [`_glAccum`](https://learn.microsoft.com/en-us/windows/win32/opengl/glaccum) | Adds the color buffer to the accumulation buffer, or writes the accumulation buffer back, by the operation given. | SUB | _UNSIGNED LONG, SINGLE | error 270 |
| [`_glAlphaFunc`](https://learn.microsoft.com/en-us/windows/win32/opengl/glalphafunc) | Sets the comparison that decides from its alpha whether a fragment is drawn. | SUB | _UNSIGNED LONG, SINGLE | error 270 |
| [`_glAreTexturesResident`](https://learn.microsoft.com/en-us/windows/win32/opengl/glaretexturesresident) | Tells whether texture objects are held in texture memory. | _UNSIGNED _BYTE | LONG, _OFFSET, _OFFSET | error 270 |
| [`_glArrayElement`](https://learn.microsoft.com/en-us/windows/win32/opengl/glarrayelement) | Gives one vertex, taken from the element of each enabled array. | SUB | LONG | error 270 |
| [`_glBegin`](https://learn.microsoft.com/en-us/windows/win32/opengl/glbegin) | Starts the vertices of a primitive, which `_glEnd` ends. | SUB | _UNSIGNED LONG | error 270 |
| [`_glBindTexture`](https://learn.microsoft.com/en-us/windows/win32/opengl/glbindtexture) | Makes a texture object the texture of a target, making the object if it is new. | SUB | _UNSIGNED LONG, _UNSIGNED LONG | error 270 |
| [`_glBitmap`](https://learn.microsoft.com/en-us/windows/win32/opengl/glbitmap) | Draws a bitmap at the raster position, and moves the raster position. | SUB | LONG, LONG, SINGLE, SINGLE, SINGLE, SINGLE, _OFFSET | error 270 |
| [`_glBlendFunc`](https://learn.microsoft.com/en-us/windows/win32/opengl/glblendfunc) | Sets how the color of a fragment is blended with the color already in the frame buffer. | SUB | _UNSIGNED LONG, _UNSIGNED LONG | error 270 |
| [`_glCallList`](https://learn.microsoft.com/en-us/windows/win32/opengl/glcalllist) | Runs a display list. | SUB | _UNSIGNED LONG | error 270 |
| [`_glCallLists`](https://learn.microsoft.com/en-us/windows/win32/opengl/glcalllists) | Runs the display lists whose numbers are in an array. | SUB | LONG, _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glClear`](https://learn.microsoft.com/en-us/windows/win32/opengl/glclear) | Clears the buffers named to their clear values. | SUB | _UNSIGNED LONG | error 270 |
| [`_glClearAccum`](https://learn.microsoft.com/en-us/windows/win32/opengl/glclearaccum) | Sets the value `_glClear` writes into the accumulation buffer. | SUB | SINGLE, SINGLE, SINGLE, SINGLE | error 270 |
| [`_glClearColor`](https://learn.microsoft.com/en-us/windows/win32/opengl/glclearcolor) | Sets the color `_glClear` writes into the color buffers. | SUB | SINGLE, SINGLE, SINGLE, SINGLE | error 270 |
| [`_glClearDepth`](https://learn.microsoft.com/en-us/windows/win32/opengl/glcleardepth) | Sets the value `_glClear` writes into the depth buffer. | SUB | DOUBLE | error 270 |
| [`_glClearIndex`](https://learn.microsoft.com/en-us/windows/win32/opengl/glclearindex) | Sets the color index `_glClear` writes into the color index buffers. | SUB | SINGLE | error 270 |
| [`_glClearStencil`](https://learn.microsoft.com/en-us/windows/win32/opengl/glclearstencil) | Sets the value `_glClear` writes into the stencil buffer. | SUB | LONG | error 270 |
| [`_glClipPlane`](https://learn.microsoft.com/en-us/windows/win32/opengl/glclipplane) | Sets one of the planes that clip all geometry. | SUB | _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glColor3b`](https://learn.microsoft.com/en-us/windows/win32/opengl/glcolor3b) | Sets the current color. | SUB | _BYTE, _BYTE, _BYTE | error 270 |
| [`_glColor3bv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glcolor3bv) | Sets the current color. | SUB | _OFFSET | error 270 |
| [`_glColor3d`](https://learn.microsoft.com/en-us/windows/win32/opengl/glcolor3d) | Sets the current color. | SUB | DOUBLE, DOUBLE, DOUBLE | error 270 |
| [`_glColor3dv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glcolor3dv) | Sets the current color. | SUB | _OFFSET | error 270 |
| [`_glColor3f`](https://learn.microsoft.com/en-us/windows/win32/opengl/glcolor3f) | Sets the current color. | SUB | SINGLE, SINGLE, SINGLE | error 270 |
| [`_glColor3fv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glcolor3fv) | Sets the current color. | SUB | _OFFSET | error 270 |
| [`_glColor3i`](https://learn.microsoft.com/en-us/windows/win32/opengl/glcolor3i) | Sets the current color. | SUB | LONG, LONG, LONG | error 270 |
| [`_glColor3iv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glcolor3iv) | Sets the current color. | SUB | _OFFSET | error 270 |
| [`_glColor3s`](https://learn.microsoft.com/en-us/windows/win32/opengl/glcolor3s) | Sets the current color. | SUB | INTEGER, INTEGER, INTEGER | error 270 |
| [`_glColor3sv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glcolor3sv) | Sets the current color. | SUB | _OFFSET | error 270 |
| [`_glColor3ub`](https://learn.microsoft.com/en-us/windows/win32/opengl/glcolor3ub) | Sets the current color. | SUB | _UNSIGNED _BYTE, _UNSIGNED _BYTE, _UNSIGNED _BYTE | error 270 |
| [`_glColor3ubv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glcolor3ubv) | Sets the current color. | SUB | _OFFSET | error 270 |
| [`_glColor3ui`](https://learn.microsoft.com/en-us/windows/win32/opengl/glcolor3ui) | Sets the current color. | SUB | _UNSIGNED LONG, _UNSIGNED LONG, _UNSIGNED LONG | error 270 |
| [`_glColor3uiv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glcolor3uiv) | Sets the current color. | SUB | _OFFSET | error 270 |
| [`_glColor3us`](https://learn.microsoft.com/en-us/windows/win32/opengl/glcolor3us) | Sets the current color. | SUB | _UNSIGNED INTEGER, _UNSIGNED INTEGER, _UNSIGNED INTEGER | error 270 |
| [`_glColor3usv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glcolor3usv) | Sets the current color. | SUB | _OFFSET | error 270 |
| [`_glColor4b`](https://learn.microsoft.com/en-us/windows/win32/opengl/glcolor4b) | Sets the current color. | SUB | _BYTE, _BYTE, _BYTE, _BYTE | error 270 |
| [`_glColor4bv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glcolor4bv) | Sets the current color. | SUB | _OFFSET | error 270 |
| [`_glColor4d`](https://learn.microsoft.com/en-us/windows/win32/opengl/glcolor4d) | Sets the current color. | SUB | DOUBLE, DOUBLE, DOUBLE, DOUBLE | error 270 |
| [`_glColor4dv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glcolor4dv) | Sets the current color. | SUB | _OFFSET | error 270 |
| [`_glColor4f`](https://learn.microsoft.com/en-us/windows/win32/opengl/glcolor4f) | Sets the current color. | SUB | SINGLE, SINGLE, SINGLE, SINGLE | error 270 |
| [`_glColor4fv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glcolor4fv) | Sets the current color. | SUB | _OFFSET | error 270 |
| [`_glColor4i`](https://learn.microsoft.com/en-us/windows/win32/opengl/glcolor4i) | Sets the current color. | SUB | LONG, LONG, LONG, LONG | error 270 |
| [`_glColor4iv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glcolor4iv) | Sets the current color. | SUB | _OFFSET | error 270 |
| [`_glColor4s`](https://learn.microsoft.com/en-us/windows/win32/opengl/glcolor4s) | Sets the current color. | SUB | INTEGER, INTEGER, INTEGER, INTEGER | error 270 |
| [`_glColor4sv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glcolor4sv) | Sets the current color. | SUB | _OFFSET | error 270 |
| [`_glColor4ub`](https://learn.microsoft.com/en-us/windows/win32/opengl/glcolor4ub) | Sets the current color. | SUB | _UNSIGNED _BYTE, _UNSIGNED _BYTE, _UNSIGNED _BYTE, _UNSIGNED _BYTE | error 270 |
| [`_glColor4ubv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glcolor4ubv) | Sets the current color. | SUB | _OFFSET | error 270 |
| [`_glColor4ui`](https://learn.microsoft.com/en-us/windows/win32/opengl/glcolor4ui) | Sets the current color. | SUB | _UNSIGNED LONG, _UNSIGNED LONG, _UNSIGNED LONG, _UNSIGNED LONG | error 270 |
| [`_glColor4uiv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glcolor4uiv) | Sets the current color. | SUB | _OFFSET | error 270 |
| [`_glColor4us`](https://learn.microsoft.com/en-us/windows/win32/opengl/glcolor4us) | Sets the current color. | SUB | _UNSIGNED INTEGER, _UNSIGNED INTEGER, _UNSIGNED INTEGER, _UNSIGNED INTEGER | error 270 |
| [`_glColor4usv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glcolor4usv) | Sets the current color. | SUB | _OFFSET | error 270 |
| [`_glColorMask`](https://learn.microsoft.com/en-us/windows/win32/opengl/glcolormask) | Turns the writing of the red, green, blue and alpha parts of the color buffers on or off. | SUB | _UNSIGNED _BYTE, _UNSIGNED _BYTE, _UNSIGNED _BYTE, _UNSIGNED _BYTE | error 270 |
| [`_glColorMaterial`](https://learn.microsoft.com/en-us/windows/win32/opengl/glcolormaterial) | Makes a material parameter follow the current color. | SUB | _UNSIGNED LONG, _UNSIGNED LONG | error 270 |
| [`_glColorPointer`](https://learn.microsoft.com/en-us/windows/win32/opengl/glcolorpointer) | Sets the array of colors that array drawing reads. | SUB | LONG, _UNSIGNED LONG, LONG, _OFFSET | error 270 |
| [`_glCopyPixels`](https://learn.microsoft.com/en-us/windows/win32/opengl/glcopypixels) | Copies a rectangle of pixels from one place of the frame buffer to another. | SUB | LONG, LONG, LONG, LONG, _UNSIGNED LONG | error 270 |
| [`_glCopyTexImage1D`](https://learn.microsoft.com/en-us/windows/win32/opengl/glcopyteximage1d) | Makes a one-dimensional texture image from pixels of the frame buffer. | SUB | _UNSIGNED LONG, LONG, _UNSIGNED LONG, LONG, LONG, LONG, LONG | error 270 |
| [`_glCopyTexImage2D`](https://learn.microsoft.com/en-us/windows/win32/opengl/glcopyteximage2d) | Makes a two-dimensional texture image from pixels of the frame buffer. | SUB | _UNSIGNED LONG, LONG, _UNSIGNED LONG, LONG, LONG, LONG, LONG, LONG | error 270 |
| [`_glCopyTexSubImage1D`](https://learn.microsoft.com/en-us/windows/win32/opengl/glcopytexsubimage1d) | Replaces part of a one-dimensional texture image with pixels of the frame buffer. | SUB | _UNSIGNED LONG, LONG, LONG, LONG, LONG, LONG | error 270 |
| [`_glCopyTexSubImage2D`](https://learn.microsoft.com/en-us/windows/win32/opengl/glcopytexsubimage2d) | Replaces part of a two-dimensional texture image with pixels of the frame buffer. | SUB | _UNSIGNED LONG, LONG, LONG, LONG, LONG, LONG, LONG, LONG | error 270 |
| [`_glCullFace`](https://learn.microsoft.com/en-us/windows/win32/opengl/glcullface) | Chooses whether front faces, back faces or both are culled. | SUB | _UNSIGNED LONG | error 270 |
| [`_glDeleteLists`](https://learn.microsoft.com/en-us/windows/win32/opengl/gldeletelists) | Deletes a range of display lists. | SUB | _UNSIGNED LONG, LONG | error 270 |
| [`_glDeleteTextures`](https://learn.microsoft.com/en-us/windows/win32/opengl/gldeletetextures) | Deletes texture objects. | SUB | LONG, _OFFSET | error 270 |
| [`_glDepthFunc`](https://learn.microsoft.com/en-us/windows/win32/opengl/gldepthfunc) | Sets the comparison of the depth test. | SUB | _UNSIGNED LONG | error 270 |
| [`_glDepthMask`](https://learn.microsoft.com/en-us/windows/win32/opengl/gldepthmask) | Turns the writing of the depth buffer on or off. | SUB | _UNSIGNED _BYTE | error 270 |
| [`_glDepthRange`](https://learn.microsoft.com/en-us/windows/win32/opengl/gldepthrange) | Sets how depth values are mapped to window coordinates. | SUB | DOUBLE, DOUBLE | error 270 |
| [`_glDisable`](https://learn.microsoft.com/en-us/windows/win32/opengl/gldisable) | Turns a capability off. | SUB | _UNSIGNED LONG | error 270 |
| [`_glDisableClientState`](https://learn.microsoft.com/en-us/windows/win32/opengl/gldisableclientstate) | Turns an array of array drawing off. | SUB | _UNSIGNED LONG | error 270 |
| [`_glDrawArrays`](https://learn.microsoft.com/en-us/windows/win32/opengl/gldrawarrays) | Draws primitives from a run of consecutive elements of the enabled arrays. | SUB | _UNSIGNED LONG, LONG, LONG | error 270 |
| [`_glDrawBuffer`](https://learn.microsoft.com/en-us/windows/win32/opengl/gldrawbuffer) | Chooses the color buffers that drawing writes into. | SUB | _UNSIGNED LONG | error 270 |
| [`_glDrawElements`](https://learn.microsoft.com/en-us/windows/win32/opengl/gldrawelements) | Draws primitives from the elements of the enabled arrays that a list of indexes names. | SUB | _UNSIGNED LONG, LONG, _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glDrawPixels`](https://learn.microsoft.com/en-us/windows/win32/opengl/gldrawpixels) | Writes a block of pixels to the frame buffer at the raster position. | SUB | LONG, LONG, _UNSIGNED LONG, _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glEdgeFlag`](https://learn.microsoft.com/en-us/windows/win32/opengl/gledgeflag) | Sets whether the vertices that follow start edges of a polygon's boundary. | SUB | _UNSIGNED _BYTE | error 270 |
| [`_glEdgeFlagPointer`](https://learn.microsoft.com/en-us/windows/win32/opengl/gledgeflagpointer) | Sets the array of edge flags that array drawing reads. | SUB | LONG, _OFFSET | error 270 |
| [`_glEdgeFlagv`](https://learn.microsoft.com/en-us/windows/win32/opengl/gledgeflagv) | Sets whether the vertices that follow start edges of a polygon's boundary. | SUB | _OFFSET | error 270 |
| [`_glEnable`](https://learn.microsoft.com/en-us/windows/win32/opengl/glenable) | Turns a capability on. | SUB | _UNSIGNED LONG | error 270 |
| [`_glEnableClientState`](https://learn.microsoft.com/en-us/windows/win32/opengl/glenableclientstate) | Turns an array of array drawing on. | SUB | _UNSIGNED LONG | error 270 |
| [`_glEnd`](https://learn.microsoft.com/en-us/windows/win32/opengl/glend) | Ends the vertices that `_glBegin` started. | SUB | none | no error |
| [`_glEndList`](https://learn.microsoft.com/en-us/windows/win32/opengl/glendlist) | Ends the display list that `_glNewList` started. | SUB | none | no error |
| [`_glEvalCoord1d`](https://learn.microsoft.com/en-us/windows/win32/opengl/glevalcoord1d) | Evaluates the enabled one- or two-dimensional maps at a point. | SUB | DOUBLE | error 270 |
| [`_glEvalCoord1dv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glevalcoord1dv) | Evaluates the enabled one- or two-dimensional maps at a point. | SUB | _OFFSET | error 270 |
| [`_glEvalCoord1f`](https://learn.microsoft.com/en-us/windows/win32/opengl/glevalcoord1f) | Evaluates the enabled one- or two-dimensional maps at a point. | SUB | SINGLE | error 270 |
| [`_glEvalCoord1fv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glevalcoord1fv) | Evaluates the enabled one- or two-dimensional maps at a point. | SUB | _OFFSET | error 270 |
| [`_glEvalCoord2d`](https://learn.microsoft.com/en-us/windows/win32/opengl/glevalcoord2d) | Evaluates the enabled one- or two-dimensional maps at a point. | SUB | DOUBLE, DOUBLE | error 270 |
| [`_glEvalCoord2dv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glevalcoord2dv) | Evaluates the enabled one- or two-dimensional maps at a point. | SUB | _OFFSET | error 270 |
| [`_glEvalCoord2f`](https://learn.microsoft.com/en-us/windows/win32/opengl/glevalcoord2f) | Evaluates the enabled one- or two-dimensional maps at a point. | SUB | SINGLE, SINGLE | error 270 |
| [`_glEvalCoord2fv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glevalcoord2fv) | Evaluates the enabled one- or two-dimensional maps at a point. | SUB | _OFFSET | error 270 |
| [`_glEvalMesh1`](https://learn.microsoft.com/en-us/windows/win32/opengl/glevalmesh1) | Evaluates the enabled one-dimensional maps over the grid of `_glMapGrid1d`, as points or lines. | SUB | _UNSIGNED LONG, LONG, LONG | error 270 |
| [`_glEvalMesh2`](https://learn.microsoft.com/en-us/windows/win32/opengl/glevalmesh2) | Evaluates the enabled two-dimensional maps over the grid of `_glMapGrid2d`, as points, lines or polygons. | SUB | _UNSIGNED LONG, LONG, LONG, LONG, LONG | error 270 |
| [`_glEvalPoint1`](https://learn.microsoft.com/en-us/windows/win32/opengl/glevalpoint1) | Evaluates the enabled maps at one point of the grid. | SUB | LONG | error 270 |
| [`_glEvalPoint2`](https://learn.microsoft.com/en-us/windows/win32/opengl/glevalpoint2) | Evaluates the enabled maps at one point of the grid. | SUB | LONG, LONG | error 270 |
| [`_glFeedbackBuffer`](https://learn.microsoft.com/en-us/windows/win32/opengl/glfeedbackbuffer) | Sets the buffer that feedback mode writes into. | SUB | LONG, _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glFinish`](https://learn.microsoft.com/en-us/windows/win32/opengl/glfinish) | Waits until every OpenGL command given so far has finished. | SUB | none | no error |
| [`_glFlush`](https://learn.microsoft.com/en-us/windows/win32/opengl/glflush) | Makes OpenGL start every command given so far, without waiting for them. | SUB | none | no error |
| [`_glFogf`](https://learn.microsoft.com/en-us/windows/win32/opengl/glfogf) | Sets a parameter of fog. | SUB | _UNSIGNED LONG, SINGLE | error 270 |
| [`_glFogfv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glfogfv) | Sets a parameter of fog. | SUB | _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glFogi`](https://learn.microsoft.com/en-us/windows/win32/opengl/glfogi) | Sets a parameter of fog. | SUB | _UNSIGNED LONG, LONG | error 270 |
| [`_glFogiv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glfogiv) | Sets a parameter of fog. | SUB | _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glFrontFace`](https://learn.microsoft.com/en-us/windows/win32/opengl/glfrontface) | Sets which winding of its vertices makes a polygon face the front. | SUB | _UNSIGNED LONG | error 270 |
| [`_glFrustum`](https://learn.microsoft.com/en-us/windows/win32/opengl/glfrustum) | Multiplies the current matrix by a perspective projection, given by the planes that bound it. | SUB | DOUBLE, DOUBLE, DOUBLE, DOUBLE, DOUBLE, DOUBLE | error 270 |
| [`_glGenLists`](https://learn.microsoft.com/en-us/windows/win32/opengl/glgenlists) | Reserves a range of numbers for new display lists. | _UNSIGNED LONG | LONG | error 270 |
| [`_glGenTextures`](https://learn.microsoft.com/en-us/windows/win32/opengl/glgentextures) | Reserves names for new texture objects. | SUB | LONG, _OFFSET | error 270 |
| [`_glGetBooleanv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glgetbooleanv) | Reads a value of OpenGL's state as booleans. | SUB | _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glGetClipPlane`](https://learn.microsoft.com/en-us/windows/win32/opengl/glgetclipplane) | Reads the equation of a clipping plane. | SUB | _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glGetDoublev`](https://learn.microsoft.com/en-us/windows/win32/opengl/glgetdoublev) | Reads a value of OpenGL's state as DOUBLE values. | SUB | _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glGetError`](https://learn.microsoft.com/en-us/windows/win32/opengl/glgeterror) | Gives the oldest error flag that is set, and clears it. | _UNSIGNED LONG | none | no error |
| [`_glGetFloatv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glgetfloatv) | Reads a value of OpenGL's state as SINGLE values. | SUB | _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glGetIntegerv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glgetintegerv) | Reads a value of OpenGL's state as integers. | SUB | _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glGetLightfv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glgetlightfv) | Reads a parameter of a light. | SUB | _UNSIGNED LONG, _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glGetLightiv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glgetlightiv) | Reads a parameter of a light. | SUB | _UNSIGNED LONG, _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glGetMapdv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glgetmapdv) | Reads a parameter of an evaluator map. | SUB | _UNSIGNED LONG, _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glGetMapfv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glgetmapfv) | Reads a parameter of an evaluator map. | SUB | _UNSIGNED LONG, _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glGetMapiv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glgetmapiv) | Reads a parameter of an evaluator map. | SUB | _UNSIGNED LONG, _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glGetMaterialfv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glgetmaterialfv) | Reads a material parameter. | SUB | _UNSIGNED LONG, _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glGetMaterialiv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glgetmaterialiv) | Reads a material parameter. | SUB | _UNSIGNED LONG, _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glGetPixelMapfv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glgetpixelmapfv) | Reads a pixel map. | SUB | _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glGetPixelMapuiv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glgetpixelmapuiv) | Reads a pixel map. | SUB | _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glGetPixelMapusv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glgetpixelmapusv) | Reads a pixel map. | SUB | _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glGetPointerv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glgetpointerv) | Reads the address of an array that array drawing reads. | SUB | _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glGetPolygonStipple`](https://learn.microsoft.com/en-us/windows/win32/opengl/glgetpolygonstipple) | Reads the pattern that fills polygons. | SUB | _OFFSET | error 270 |
| [`_glGetString`](https://learn.microsoft.com/en-us/windows/win32/opengl/glgetstring) | Gives a text about the OpenGL connection: its vendor, renderer, version or extensions. | STRING | _UNSIGNED LONG | error 270 |
| [`_glGetTexEnvfv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glgettexenvfv) | Reads a texture environment parameter. | SUB | _UNSIGNED LONG, _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glGetTexEnviv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glgettexenviv) | Reads a texture environment parameter. | SUB | _UNSIGNED LONG, _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glGetTexGendv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glgettexgendv) | Reads a parameter of the generation of texture coordinates. | SUB | _UNSIGNED LONG, _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glGetTexGenfv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glgettexgenfv) | Reads a parameter of the generation of texture coordinates. | SUB | _UNSIGNED LONG, _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glGetTexGeniv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glgettexgeniv) | Reads a parameter of the generation of texture coordinates. | SUB | _UNSIGNED LONG, _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glGetTexImage`](https://learn.microsoft.com/en-us/windows/win32/opengl/glgetteximage) | Reads the image of a texture. | SUB | _UNSIGNED LONG, LONG, _UNSIGNED LONG, _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glGetTexLevelParameterfv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glgettexlevelparameterfv) | Reads a parameter of one level of detail of a texture. | SUB | _UNSIGNED LONG, LONG, _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glGetTexLevelParameteriv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glgettexlevelparameteriv) | Reads a parameter of one level of detail of a texture. | SUB | _UNSIGNED LONG, LONG, _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glGetTexParameterfv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glgettexparameterfv) | Reads a texture parameter. | SUB | _UNSIGNED LONG, _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glGetTexParameteriv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glgettexparameteriv) | Reads a texture parameter. | SUB | _UNSIGNED LONG, _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glHint`](https://learn.microsoft.com/en-us/windows/win32/opengl/glhint) | Asks for speed or for quality in a behavior that OpenGL may do either way. | SUB | _UNSIGNED LONG, _UNSIGNED LONG | error 270 |
| [`_glIndexd`](https://learn.microsoft.com/en-us/windows/win32/opengl/glindexd) | Sets the current color index. | SUB | DOUBLE | error 270 |
| [`_glIndexdv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glindexdv) | Sets the current color index. | SUB | _OFFSET | error 270 |
| [`_glIndexf`](https://learn.microsoft.com/en-us/windows/win32/opengl/glindexf) | Sets the current color index. | SUB | SINGLE | error 270 |
| [`_glIndexfv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glindexfv) | Sets the current color index. | SUB | _OFFSET | error 270 |
| [`_glIndexi`](https://learn.microsoft.com/en-us/windows/win32/opengl/glindexi) | Sets the current color index. | SUB | LONG | error 270 |
| [`_glIndexiv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glindexiv) | Sets the current color index. | SUB | _OFFSET | error 270 |
| [`_glIndexMask`](https://learn.microsoft.com/en-us/windows/win32/opengl/glindexmask) | Sets which bits of the color index buffers can be written. | SUB | _UNSIGNED LONG | error 270 |
| [`_glIndexPointer`](https://learn.microsoft.com/en-us/windows/win32/opengl/glindexpointer) | Sets the array of color indexes that array drawing reads. | SUB | _UNSIGNED LONG, LONG, _OFFSET | error 270 |
| [`_glIndexs`](https://learn.microsoft.com/en-us/windows/win32/opengl/glindexs) | Sets the current color index. | SUB | INTEGER | error 270 |
| [`_glIndexsv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glindexsv) | Sets the current color index. | SUB | _OFFSET | error 270 |
| [`_glIndexub`](https://learn.microsoft.com/en-us/windows/win32/opengl/glindex-functions) | Sets the current color index. | SUB | _UNSIGNED _BYTE | error 270 |
| [`_glIndexubv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glindex-functions) | Sets the current color index. | SUB | _OFFSET | error 270 |
| [`_glInitNames`](https://learn.microsoft.com/en-us/windows/win32/opengl/glinitnames) | Empties the name stack of selection mode. | SUB | none | no error |
| [`_glInterleavedArrays`](https://learn.microsoft.com/en-us/windows/win32/opengl/glinterleavedarrays) | Sets and turns on several arrays at once, from one array that holds them interleaved. | SUB | _UNSIGNED LONG, LONG, _OFFSET | error 270 |
| [`_glIsEnabled`](https://learn.microsoft.com/en-us/windows/win32/opengl/glisenabled) | Tells whether a capability is on. | _UNSIGNED _BYTE | _UNSIGNED LONG | error 270 |
| [`_glIsList`](https://learn.microsoft.com/en-us/windows/win32/opengl/glislist) | Tells whether a number is that of a display list. | _UNSIGNED _BYTE | _UNSIGNED LONG | error 270 |
| [`_glIsTexture`](https://learn.microsoft.com/en-us/windows/win32/opengl/glistexture) | Tells whether a name is that of a texture object. | _UNSIGNED _BYTE | _UNSIGNED LONG | error 270 |
| [`_glLightf`](https://learn.microsoft.com/en-us/windows/win32/opengl/gllightf) | Sets a parameter of a light. | SUB | _UNSIGNED LONG, _UNSIGNED LONG, SINGLE | error 270 |
| [`_glLightfv`](https://learn.microsoft.com/en-us/windows/win32/opengl/gllightfv) | Sets a parameter of a light. | SUB | _UNSIGNED LONG, _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glLighti`](https://learn.microsoft.com/en-us/windows/win32/opengl/gllighti) | Sets a parameter of a light. | SUB | _UNSIGNED LONG, _UNSIGNED LONG, LONG | error 270 |
| [`_glLightiv`](https://learn.microsoft.com/en-us/windows/win32/opengl/gllightiv) | Sets a parameter of a light. | SUB | _UNSIGNED LONG, _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glLightModelf`](https://learn.microsoft.com/en-us/windows/win32/opengl/gllightmodelf) | Sets a parameter of the lighting model. | SUB | _UNSIGNED LONG, SINGLE | error 270 |
| [`_glLightModelfv`](https://learn.microsoft.com/en-us/windows/win32/opengl/gllightmodelfv) | Sets a parameter of the lighting model. | SUB | _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glLightModeli`](https://learn.microsoft.com/en-us/windows/win32/opengl/gllightmodeli) | Sets a parameter of the lighting model. | SUB | _UNSIGNED LONG, LONG | error 270 |
| [`_glLightModeliv`](https://learn.microsoft.com/en-us/windows/win32/opengl/gllightmodeliv) | Sets a parameter of the lighting model. | SUB | _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glLineStipple`](https://learn.microsoft.com/en-us/windows/win32/opengl/gllinestipple) | Sets the pattern of dashed lines. | SUB | LONG, _UNSIGNED INTEGER | error 270 |
| [`_glLineWidth`](https://learn.microsoft.com/en-us/windows/win32/opengl/gllinewidth) | Sets the width of lines. | SUB | SINGLE | error 270 |
| [`_glListBase`](https://learn.microsoft.com/en-us/windows/win32/opengl/gllistbase) | Sets the number that `_glCallLists` adds to each display list number. | SUB | _UNSIGNED LONG | error 270 |
| [`_glLoadIdentity`](https://learn.microsoft.com/en-us/windows/win32/opengl/glloadidentity) | Replaces the current matrix with the identity matrix. | SUB | none | no error |
| [`_glLoadMatrixd`](https://learn.microsoft.com/en-us/windows/win32/opengl/glloadmatrixd) | Replaces the current matrix with the one given. | SUB | _OFFSET | error 270 |
| [`_glLoadMatrixf`](https://learn.microsoft.com/en-us/windows/win32/opengl/glloadmatrixf) | Replaces the current matrix with the one given. | SUB | _OFFSET | error 270 |
| [`_glLoadName`](https://learn.microsoft.com/en-us/windows/win32/opengl/glloadname) | Replaces the name on top of the name stack. | SUB | _UNSIGNED LONG | error 270 |
| [`_glLogicOp`](https://learn.microsoft.com/en-us/windows/win32/opengl/gllogicop) | Sets the logical operation that combines a fragment with the frame buffer. | SUB | _UNSIGNED LONG | error 270 |
| [`_glMap1d`](https://learn.microsoft.com/en-us/windows/win32/opengl/glmap1d) | Defines a one-dimensional evaluator map. | SUB | _UNSIGNED LONG, DOUBLE, DOUBLE, LONG, LONG, _OFFSET | error 270 |
| [`_glMap1f`](https://learn.microsoft.com/en-us/windows/win32/opengl/glmap1f) | Defines a one-dimensional evaluator map. | SUB | _UNSIGNED LONG, SINGLE, SINGLE, LONG, LONG, _OFFSET | error 270 |
| [`_glMap2d`](https://learn.microsoft.com/en-us/windows/win32/opengl/glmap2d) | Defines a two-dimensional evaluator map. | SUB | _UNSIGNED LONG, DOUBLE, DOUBLE, LONG, LONG, DOUBLE, DOUBLE, LONG, LONG, _OFFSET | error 270 |
| [`_glMap2f`](https://learn.microsoft.com/en-us/windows/win32/opengl/glmap2f) | Defines a two-dimensional evaluator map. | SUB | _UNSIGNED LONG, SINGLE, SINGLE, LONG, LONG, SINGLE, SINGLE, LONG, LONG, _OFFSET | error 270 |
| [`_glMapGrid1d`](https://learn.microsoft.com/en-us/windows/win32/opengl/glmapgrid1d) | Defines the one-dimensional grid of `_glEvalMesh1` and `_glEvalPoint1`. | SUB | LONG, DOUBLE, DOUBLE | error 270 |
| [`_glMapGrid1f`](https://learn.microsoft.com/en-us/windows/win32/opengl/glmapgrid1f) | Defines the one-dimensional grid of `_glEvalMesh1` and `_glEvalPoint1`. | SUB | LONG, SINGLE, SINGLE | error 270 |
| [`_glMapGrid2d`](https://learn.microsoft.com/en-us/windows/win32/opengl/glmapgrid2d) | Defines the two-dimensional grid of `_glEvalMesh2` and `_glEvalPoint2`. | SUB | LONG, DOUBLE, DOUBLE, LONG, DOUBLE, DOUBLE | error 270 |
| [`_glMapGrid2f`](https://learn.microsoft.com/en-us/windows/win32/opengl/glmapgrid2f) | Defines the two-dimensional grid of `_glEvalMesh2` and `_glEvalPoint2`. | SUB | LONG, SINGLE, SINGLE, LONG, SINGLE, SINGLE | error 270 |
| [`_glMaterialf`](https://learn.microsoft.com/en-us/windows/win32/opengl/glmaterialf) | Sets a material parameter of lighting. | SUB | _UNSIGNED LONG, _UNSIGNED LONG, SINGLE | error 270 |
| [`_glMaterialfv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glmaterialfv) | Sets a material parameter of lighting. | SUB | _UNSIGNED LONG, _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glMateriali`](https://learn.microsoft.com/en-us/windows/win32/opengl/glmateriali) | Sets a material parameter of lighting. | SUB | _UNSIGNED LONG, _UNSIGNED LONG, LONG | error 270 |
| [`_glMaterialiv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glmaterialiv) | Sets a material parameter of lighting. | SUB | _UNSIGNED LONG, _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glMatrixMode`](https://learn.microsoft.com/en-us/windows/win32/opengl/glmatrixmode) | Chooses the matrix that the matrix routines change. | SUB | _UNSIGNED LONG | error 270 |
| [`_glMultMatrixd`](https://learn.microsoft.com/en-us/windows/win32/opengl/glmultmatrixd) | Multiplies the current matrix by the one given. | SUB | _OFFSET | error 270 |
| [`_glMultMatrixf`](https://learn.microsoft.com/en-us/windows/win32/opengl/glmultmatrixf) | Multiplies the current matrix by the one given. | SUB | _OFFSET | error 270 |
| [`_glNewList`](https://learn.microsoft.com/en-us/windows/win32/opengl/glnewlist) | Starts a new display list, or one that replaces a list, which `_glEndList` ends. | SUB | _UNSIGNED LONG, _UNSIGNED LONG | error 270 |
| [`_glNormal3b`](https://learn.microsoft.com/en-us/windows/win32/opengl/glnormal3b) | Sets the current normal vector. | SUB | _BYTE, _BYTE, _BYTE | error 270 |
| [`_glNormal3bv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glnormal3bv) | Sets the current normal vector. | SUB | _OFFSET | error 270 |
| [`_glNormal3d`](https://learn.microsoft.com/en-us/windows/win32/opengl/glnormal3d) | Sets the current normal vector. | SUB | DOUBLE, DOUBLE, DOUBLE | error 270 |
| [`_glNormal3dv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glnormal3dv) | Sets the current normal vector. | SUB | _OFFSET | error 270 |
| [`_glNormal3f`](https://learn.microsoft.com/en-us/windows/win32/opengl/glnormal3f) | Sets the current normal vector. | SUB | SINGLE, SINGLE, SINGLE | error 270 |
| [`_glNormal3fv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glnormal3fv) | Sets the current normal vector. | SUB | _OFFSET | error 270 |
| [`_glNormal3i`](https://learn.microsoft.com/en-us/windows/win32/opengl/glnormal3i) | Sets the current normal vector. | SUB | LONG, LONG, LONG | error 270 |
| [`_glNormal3iv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glnormal3iv) | Sets the current normal vector. | SUB | _OFFSET | error 270 |
| [`_glNormal3s`](https://learn.microsoft.com/en-us/windows/win32/opengl/glnormal3s) | Sets the current normal vector. | SUB | INTEGER, INTEGER, INTEGER | error 270 |
| [`_glNormal3sv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glnormal3sv) | Sets the current normal vector. | SUB | _OFFSET | error 270 |
| [`_glNormalPointer`](https://learn.microsoft.com/en-us/windows/win32/opengl/glnormalpointer) | Sets the array of normal vectors that array drawing reads. | SUB | _UNSIGNED LONG, LONG, _OFFSET | error 270 |
| [`_glOrtho`](https://learn.microsoft.com/en-us/windows/win32/opengl/glortho) | Multiplies the current matrix by an orthographic projection. | SUB | DOUBLE, DOUBLE, DOUBLE, DOUBLE, DOUBLE, DOUBLE | error 270 |
| [`_glPassThrough`](https://learn.microsoft.com/en-us/windows/win32/opengl/glpassthrough) | Puts a marker into the feedback buffer. | SUB | SINGLE | error 270 |
| [`_glPixelMapfv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glpixelmapfv) | Sets a map that pixel transfers apply. | SUB | _UNSIGNED LONG, LONG, _OFFSET | error 270 |
| [`_glPixelMapuiv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glpixelmapuiv) | Sets a map that pixel transfers apply. | SUB | _UNSIGNED LONG, LONG, _OFFSET | error 270 |
| [`_glPixelMapusv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glpixelmapusv) | Sets a map that pixel transfers apply. | SUB | _UNSIGNED LONG, LONG, _OFFSET | error 270 |
| [`_glPixelStoref`](https://learn.microsoft.com/en-us/windows/win32/opengl/glpixelstoref) | Sets how pixels are laid out in memory when they are read or written. | SUB | _UNSIGNED LONG, SINGLE | error 270 |
| [`_glPixelStorei`](https://learn.microsoft.com/en-us/windows/win32/opengl/glpixelstorei) | Sets how pixels are laid out in memory when they are read or written. | SUB | _UNSIGNED LONG, LONG | error 270 |
| [`_glPixelTransferf`](https://learn.microsoft.com/en-us/windows/win32/opengl/glpixeltransferf) | Sets a parameter of pixel transfers. | SUB | _UNSIGNED LONG, SINGLE | error 270 |
| [`_glPixelTransferi`](https://learn.microsoft.com/en-us/windows/win32/opengl/glpixeltransferi) | Sets a parameter of pixel transfers. | SUB | _UNSIGNED LONG, LONG | error 270 |
| [`_glPixelZoom`](https://learn.microsoft.com/en-us/windows/win32/opengl/glpixelzoom) | Sets the scale of pixels that `_glDrawPixels` and `_glCopyPixels` draw. | SUB | SINGLE, SINGLE | error 270 |
| [`_glPointSize`](https://learn.microsoft.com/en-us/windows/win32/opengl/glpointsize) | Sets the diameter of points. | SUB | SINGLE | error 270 |
| [`_glPolygonMode`](https://learn.microsoft.com/en-us/windows/win32/opengl/glpolygonmode) | Chooses whether polygons are drawn as points, as lines or filled. | SUB | _UNSIGNED LONG, _UNSIGNED LONG | error 270 |
| [`_glPolygonOffset`](https://learn.microsoft.com/en-us/windows/win32/opengl/glpolygonoffset) | Sets the offset added to the depth of polygons. | SUB | SINGLE, SINGLE | error 270 |
| [`_glPolygonStipple`](https://learn.microsoft.com/en-us/windows/win32/opengl/glpolygonstipple) | Sets the pattern that fills polygons. | SUB | _OFFSET | error 270 |
| [`_glPopAttrib`](https://learn.microsoft.com/en-us/windows/win32/opengl/glpopattrib) | Restores the attributes that the last `_glPushAttrib` saved. | SUB | none | no error |
| [`_glPopClientAttrib`](https://learn.microsoft.com/en-us/windows/win32/opengl/glpopclientattrib) | Restores the client attributes that the last `_glPushClientAttrib` saved. | SUB | none | no error |
| [`_glPopMatrix`](https://learn.microsoft.com/en-us/windows/win32/opengl/glpopmatrix) | Restores the matrix that the last `_glPushMatrix` saved. | SUB | none | no error |
| [`_glPopName`](https://learn.microsoft.com/en-us/windows/win32/opengl/glpopname) | Removes the name on top of the name stack. | SUB | none | no error |
| [`_glPrioritizeTextures`](https://learn.microsoft.com/en-us/windows/win32/opengl/glprioritizetextures) | Sets which texture objects should stay in texture memory first. | SUB | LONG, _OFFSET, _OFFSET | error 270 |
| [`_glPushAttrib`](https://learn.microsoft.com/en-us/windows/win32/opengl/glpushattrib) | Saves groups of attributes on the attribute stack. | SUB | _UNSIGNED LONG | error 270 |
| [`_glPushClientAttrib`](https://learn.microsoft.com/en-us/windows/win32/opengl/glpushclientattrib) | Saves groups of client attributes, such as the arrays, on the client attribute stack. | SUB | _UNSIGNED LONG | error 270 |
| [`_glPushMatrix`](https://learn.microsoft.com/en-us/windows/win32/opengl/glpushmatrix) | Saves a copy of the current matrix on its stack. | SUB | none | no error |
| [`_glPushName`](https://learn.microsoft.com/en-us/windows/win32/opengl/glpushname) | Puts a name on top of the name stack. | SUB | _UNSIGNED LONG | error 270 |
| [`_glRasterPos2d`](https://learn.microsoft.com/en-us/windows/win32/opengl/glrasterpos2d) | Sets the raster position, where pixels and bitmaps are drawn. | SUB | DOUBLE, DOUBLE | error 270 |
| [`_glRasterPos2dv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glrasterpos2dv) | Sets the raster position, where pixels and bitmaps are drawn. | SUB | _OFFSET | error 270 |
| [`_glRasterPos2f`](https://learn.microsoft.com/en-us/windows/win32/opengl/glrasterpos2f) | Sets the raster position, where pixels and bitmaps are drawn. | SUB | SINGLE, SINGLE | error 270 |
| [`_glRasterPos2fv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glrasterpos2fv) | Sets the raster position, where pixels and bitmaps are drawn. | SUB | _OFFSET | error 270 |
| [`_glRasterPos2i`](https://learn.microsoft.com/en-us/windows/win32/opengl/glrasterpos2i) | Sets the raster position, where pixels and bitmaps are drawn. | SUB | LONG, LONG | error 270 |
| [`_glRasterPos2iv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glrasterpos2iv) | Sets the raster position, where pixels and bitmaps are drawn. | SUB | _OFFSET | error 270 |
| [`_glRasterPos2s`](https://learn.microsoft.com/en-us/windows/win32/opengl/glrasterpos2s) | Sets the raster position, where pixels and bitmaps are drawn. | SUB | INTEGER, INTEGER | error 270 |
| [`_glRasterPos2sv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glrasterpos2sv) | Sets the raster position, where pixels and bitmaps are drawn. | SUB | _OFFSET | error 270 |
| [`_glRasterPos3d`](https://learn.microsoft.com/en-us/windows/win32/opengl/glrasterpos3d) | Sets the raster position, where pixels and bitmaps are drawn. | SUB | DOUBLE, DOUBLE, DOUBLE | error 270 |
| [`_glRasterPos3dv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glrasterpos3dv) | Sets the raster position, where pixels and bitmaps are drawn. | SUB | _OFFSET | error 270 |
| [`_glRasterPos3f`](https://learn.microsoft.com/en-us/windows/win32/opengl/glrasterpos3f) | Sets the raster position, where pixels and bitmaps are drawn. | SUB | SINGLE, SINGLE, SINGLE | error 270 |
| [`_glRasterPos3fv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glrasterpos3fv) | Sets the raster position, where pixels and bitmaps are drawn. | SUB | _OFFSET | error 270 |
| [`_glRasterPos3i`](https://learn.microsoft.com/en-us/windows/win32/opengl/glrasterpos3i) | Sets the raster position, where pixels and bitmaps are drawn. | SUB | LONG, LONG, LONG | error 270 |
| [`_glRasterPos3iv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glrasterpos3iv) | Sets the raster position, where pixels and bitmaps are drawn. | SUB | _OFFSET | error 270 |
| [`_glRasterPos3s`](https://learn.microsoft.com/en-us/windows/win32/opengl/glrasterpos3s) | Sets the raster position, where pixels and bitmaps are drawn. | SUB | INTEGER, INTEGER, INTEGER | error 270 |
| [`_glRasterPos3sv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glrasterpos3sv) | Sets the raster position, where pixels and bitmaps are drawn. | SUB | _OFFSET | error 270 |
| [`_glRasterPos4d`](https://learn.microsoft.com/en-us/windows/win32/opengl/glrasterpos4d) | Sets the raster position, where pixels and bitmaps are drawn. | SUB | DOUBLE, DOUBLE, DOUBLE, DOUBLE | error 270 |
| [`_glRasterPos4dv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glrasterpos4dv) | Sets the raster position, where pixels and bitmaps are drawn. | SUB | _OFFSET | error 270 |
| [`_glRasterPos4f`](https://learn.microsoft.com/en-us/windows/win32/opengl/glrasterpos4f) | Sets the raster position, where pixels and bitmaps are drawn. | SUB | SINGLE, SINGLE, SINGLE, SINGLE | error 270 |
| [`_glRasterPos4fv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glrasterpos4fv) | Sets the raster position, where pixels and bitmaps are drawn. | SUB | _OFFSET | error 270 |
| [`_glRasterPos4i`](https://learn.microsoft.com/en-us/windows/win32/opengl/glrasterpos4i) | Sets the raster position, where pixels and bitmaps are drawn. | SUB | LONG, LONG, LONG, LONG | error 270 |
| [`_glRasterPos4iv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glrasterpos4iv) | Sets the raster position, where pixels and bitmaps are drawn. | SUB | _OFFSET | error 270 |
| [`_glRasterPos4s`](https://learn.microsoft.com/en-us/windows/win32/opengl/glrasterpos4s) | Sets the raster position, where pixels and bitmaps are drawn. | SUB | INTEGER, INTEGER, INTEGER, INTEGER | error 270 |
| [`_glRasterPos4sv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glrasterpos4sv) | Sets the raster position, where pixels and bitmaps are drawn. | SUB | _OFFSET | error 270 |
| [`_glReadBuffer`](https://learn.microsoft.com/en-us/windows/win32/opengl/glreadbuffer) | Chooses the color buffer that pixels are read from. | SUB | _UNSIGNED LONG | error 270 |
| [`_glReadPixels`](https://learn.microsoft.com/en-us/windows/win32/opengl/glreadpixels) | Reads a block of pixels from the frame buffer. | SUB | LONG, LONG, LONG, LONG, _UNSIGNED LONG, _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glRectd`](https://learn.microsoft.com/en-us/windows/win32/opengl/glrectd) | Draws a rectangle, given by two opposite corners. | SUB | DOUBLE, DOUBLE, DOUBLE, DOUBLE | error 270 |
| [`_glRectdv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glrectdv) | Draws a rectangle, given by two opposite corners. | SUB | _OFFSET, _OFFSET | error 270 |
| [`_glRectf`](https://learn.microsoft.com/en-us/windows/win32/opengl/glrectf) | Draws a rectangle, given by two opposite corners. | SUB | SINGLE, SINGLE, SINGLE, SINGLE | error 270 |
| [`_glRectfv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glrectfv) | Draws a rectangle, given by two opposite corners. | SUB | _OFFSET, _OFFSET | error 270 |
| [`_glRecti`](https://learn.microsoft.com/en-us/windows/win32/opengl/glrecti) | Draws a rectangle, given by two opposite corners. | SUB | LONG, LONG, LONG, LONG | error 270 |
| [`_glRectiv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glrectiv) | Draws a rectangle, given by two opposite corners. | SUB | _OFFSET, _OFFSET | error 270 |
| [`_glRects`](https://learn.microsoft.com/en-us/windows/win32/opengl/glrects) | Draws a rectangle, given by two opposite corners. | SUB | INTEGER, INTEGER, INTEGER, INTEGER | error 270 |
| [`_glRectsv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glrectsv) | Draws a rectangle, given by two opposite corners. | SUB | _OFFSET, _OFFSET | error 270 |
| [`_glRenderMode`](https://learn.microsoft.com/en-us/windows/win32/opengl/glrendermode) | Chooses drawing, selection or feedback mode. | LONG | _UNSIGNED LONG | error 270 |
| [`_glRotated`](https://learn.microsoft.com/en-us/windows/win32/opengl/glrotated) | Multiplies the current matrix by a rotation about an axis. | SUB | DOUBLE, DOUBLE, DOUBLE, DOUBLE | error 270 |
| [`_glRotatef`](https://learn.microsoft.com/en-us/windows/win32/opengl/glrotatef) | Multiplies the current matrix by a rotation about an axis. | SUB | SINGLE, SINGLE, SINGLE, SINGLE | error 270 |
| [`_glScaled`](https://learn.microsoft.com/en-us/windows/win32/opengl/glscaled) | Multiplies the current matrix by a scaling. | SUB | DOUBLE, DOUBLE, DOUBLE | error 270 |
| [`_glScalef`](https://learn.microsoft.com/en-us/windows/win32/opengl/glscalef) | Multiplies the current matrix by a scaling. | SUB | SINGLE, SINGLE, SINGLE | error 270 |
| [`_glScissor`](https://learn.microsoft.com/en-us/windows/win32/opengl/glscissor) | Sets the rectangle of the scissor test. | SUB | LONG, LONG, LONG, LONG | error 270 |
| [`_glSelectBuffer`](https://learn.microsoft.com/en-us/windows/win32/opengl/glselectbuffer) | Sets the buffer that selection mode writes into. | SUB | LONG, _OFFSET | error 270 |
| [`_glShadeModel`](https://learn.microsoft.com/en-us/windows/win32/opengl/glshademodel) | Chooses flat or smooth shading. | SUB | _UNSIGNED LONG | error 270 |
| [`_glStencilFunc`](https://learn.microsoft.com/en-us/windows/win32/opengl/glstencilfunc) | Sets the comparison and the reference value of the stencil test. | SUB | _UNSIGNED LONG, LONG, _UNSIGNED LONG | error 270 |
| [`_glStencilMask`](https://learn.microsoft.com/en-us/windows/win32/opengl/glstencilmask) | Sets which bits of the stencil buffer can be written. | SUB | _UNSIGNED LONG | error 270 |
| [`_glStencilOp`](https://learn.microsoft.com/en-us/windows/win32/opengl/glstencilop) | Sets what the stencil test does to the stencil buffer when it fails or passes. | SUB | _UNSIGNED LONG, _UNSIGNED LONG, _UNSIGNED LONG | error 270 |
| [`_glTexCoord1d`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexcoord1d) | Sets the current texture coordinates. | SUB | DOUBLE | error 270 |
| [`_glTexCoord1dv`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexcoord1dv) | Sets the current texture coordinates. | SUB | _OFFSET | error 270 |
| [`_glTexCoord1f`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexcoord1f) | Sets the current texture coordinates. | SUB | SINGLE | error 270 |
| [`_glTexCoord1fv`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexcoord1fv) | Sets the current texture coordinates. | SUB | _OFFSET | error 270 |
| [`_glTexCoord1i`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexcoord1i) | Sets the current texture coordinates. | SUB | LONG | error 270 |
| [`_glTexCoord1iv`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexcoord1iv) | Sets the current texture coordinates. | SUB | _OFFSET | error 270 |
| [`_glTexCoord1s`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexcoord1s) | Sets the current texture coordinates. | SUB | INTEGER | error 270 |
| [`_glTexCoord1sv`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexcoord1sv) | Sets the current texture coordinates. | SUB | _OFFSET | error 270 |
| [`_glTexCoord2d`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexcoord2d) | Sets the current texture coordinates. | SUB | DOUBLE, DOUBLE | error 270 |
| [`_glTexCoord2dv`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexcoord2dv) | Sets the current texture coordinates. | SUB | _OFFSET | error 270 |
| [`_glTexCoord2f`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexcoord2f) | Sets the current texture coordinates. | SUB | SINGLE, SINGLE | error 270 |
| [`_glTexCoord2fv`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexcoord2fv) | Sets the current texture coordinates. | SUB | _OFFSET | error 270 |
| [`_glTexCoord2i`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexcoord2i) | Sets the current texture coordinates. | SUB | LONG, LONG | error 270 |
| [`_glTexCoord2iv`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexcoord2iv) | Sets the current texture coordinates. | SUB | _OFFSET | error 270 |
| [`_glTexCoord2s`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexcoord2s) | Sets the current texture coordinates. | SUB | INTEGER, INTEGER | error 270 |
| [`_glTexCoord2sv`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexcoord2sv) | Sets the current texture coordinates. | SUB | _OFFSET | error 270 |
| [`_glTexCoord3d`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexcoord3d) | Sets the current texture coordinates. | SUB | DOUBLE, DOUBLE, DOUBLE | error 270 |
| [`_glTexCoord3dv`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexcoord3dv) | Sets the current texture coordinates. | SUB | _OFFSET | error 270 |
| [`_glTexCoord3f`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexcoord3f) | Sets the current texture coordinates. | SUB | SINGLE, SINGLE, SINGLE | error 270 |
| [`_glTexCoord3fv`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexcoord3fv) | Sets the current texture coordinates. | SUB | _OFFSET | error 270 |
| [`_glTexCoord3i`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexcoord3i) | Sets the current texture coordinates. | SUB | LONG, LONG, LONG | error 270 |
| [`_glTexCoord3iv`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexcoord3iv) | Sets the current texture coordinates. | SUB | _OFFSET | error 270 |
| [`_glTexCoord3s`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexcoord3s) | Sets the current texture coordinates. | SUB | INTEGER, INTEGER, INTEGER | error 270 |
| [`_glTexCoord3sv`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexcoord3sv) | Sets the current texture coordinates. | SUB | _OFFSET | error 270 |
| [`_glTexCoord4d`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexcoord4d) | Sets the current texture coordinates. | SUB | DOUBLE, DOUBLE, DOUBLE, DOUBLE | error 270 |
| [`_glTexCoord4dv`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexcoord4dv) | Sets the current texture coordinates. | SUB | _OFFSET | error 270 |
| [`_glTexCoord4f`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexcoord4f) | Sets the current texture coordinates. | SUB | SINGLE, SINGLE, SINGLE, SINGLE | error 270 |
| [`_glTexCoord4fv`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexcoord4fv) | Sets the current texture coordinates. | SUB | _OFFSET | error 270 |
| [`_glTexCoord4i`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexcoord4i) | Sets the current texture coordinates. | SUB | LONG, LONG, LONG, LONG | error 270 |
| [`_glTexCoord4iv`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexcoord4iv) | Sets the current texture coordinates. | SUB | _OFFSET | error 270 |
| [`_glTexCoord4s`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexcoord4s) | Sets the current texture coordinates. | SUB | INTEGER, INTEGER, INTEGER, INTEGER | error 270 |
| [`_glTexCoord4sv`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexcoord4sv) | Sets the current texture coordinates. | SUB | _OFFSET | error 270 |
| [`_glTexCoordPointer`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexcoordpointer) | Sets the array of texture coordinates that array drawing reads. | SUB | LONG, _UNSIGNED LONG, LONG, _OFFSET | error 270 |
| [`_glTexEnvf`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexenvf) | Sets a texture environment parameter. | SUB | _UNSIGNED LONG, _UNSIGNED LONG, SINGLE | error 270 |
| [`_glTexEnvfv`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexenvfv) | Sets a texture environment parameter. | SUB | _UNSIGNED LONG, _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glTexEnvi`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexenvi) | Sets a texture environment parameter. | SUB | _UNSIGNED LONG, _UNSIGNED LONG, LONG | error 270 |
| [`_glTexEnviv`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexenviv) | Sets a texture environment parameter. | SUB | _UNSIGNED LONG, _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glTexGend`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexgend) | Sets how texture coordinates are generated. | SUB | _UNSIGNED LONG, _UNSIGNED LONG, DOUBLE | error 270 |
| [`_glTexGendv`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexgendv) | Sets how texture coordinates are generated. | SUB | _UNSIGNED LONG, _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glTexGenf`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexgenf) | Sets how texture coordinates are generated. | SUB | _UNSIGNED LONG, _UNSIGNED LONG, SINGLE | error 270 |
| [`_glTexGenfv`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexgenfv) | Sets how texture coordinates are generated. | SUB | _UNSIGNED LONG, _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glTexGeni`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexgeni) | Sets how texture coordinates are generated. | SUB | _UNSIGNED LONG, _UNSIGNED LONG, LONG | error 270 |
| [`_glTexGeniv`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexgeniv) | Sets how texture coordinates are generated. | SUB | _UNSIGNED LONG, _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glTexImage1D`](https://learn.microsoft.com/en-us/windows/win32/opengl/glteximage1d) | Defines a one-dimensional texture image. | SUB | _UNSIGNED LONG, LONG, LONG, LONG, LONG, _UNSIGNED LONG, _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glTexImage2D`](https://learn.microsoft.com/en-us/windows/win32/opengl/glteximage2d) | Defines a two-dimensional texture image. | SUB | _UNSIGNED LONG, LONG, LONG, LONG, LONG, LONG, _UNSIGNED LONG, _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glTexParameterf`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexparameterf) | Sets a texture parameter. | SUB | _UNSIGNED LONG, _UNSIGNED LONG, SINGLE | error 270 |
| [`_glTexParameterfv`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexparameterfv) | Sets a texture parameter. | SUB | _UNSIGNED LONG, _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glTexParameteri`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexparameteri) | Sets a texture parameter. | SUB | _UNSIGNED LONG, _UNSIGNED LONG, LONG | error 270 |
| [`_glTexParameteriv`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexparameteriv) | Sets a texture parameter. | SUB | _UNSIGNED LONG, _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glTexSubImage1D`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexsubimage1d) | Replaces part of an existing one-dimensional texture image. | SUB | _UNSIGNED LONG, LONG, LONG, LONG, _UNSIGNED LONG, _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glTexSubImage2D`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltexsubimage2d) | Replaces part of an existing two-dimensional texture image. | SUB | _UNSIGNED LONG, LONG, LONG, LONG, LONG, LONG, _UNSIGNED LONG, _UNSIGNED LONG, _OFFSET | error 270 |
| [`_glTranslated`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltranslated) | Multiplies the current matrix by a translation. | SUB | DOUBLE, DOUBLE, DOUBLE | error 270 |
| [`_glTranslatef`](https://learn.microsoft.com/en-us/windows/win32/opengl/gltranslatef) | Multiplies the current matrix by a translation. | SUB | SINGLE, SINGLE, SINGLE | error 270 |
| [`_gluPerspective`](https://learn.microsoft.com/en-us/windows/win32/opengl/gluperspective) | Multiplies the current matrix by a perspective projection, given by a field of view, an aspect ratio and the near and far planes. | SUB | DOUBLE, DOUBLE, DOUBLE, DOUBLE | no error |
| [`_glVertex2d`](https://learn.microsoft.com/en-us/windows/win32/opengl/glvertex2d) | Gives a vertex of the primitive between `_glBegin` and `_glEnd`. | SUB | DOUBLE, DOUBLE | error 270 |
| [`_glVertex2dv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glvertex2dv) | Gives a vertex of the primitive between `_glBegin` and `_glEnd`. | SUB | _OFFSET | error 270 |
| [`_glVertex2f`](https://learn.microsoft.com/en-us/windows/win32/opengl/glvertex2f) | Gives a vertex of the primitive between `_glBegin` and `_glEnd`. | SUB | SINGLE, SINGLE | error 270 |
| [`_glVertex2fv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glvertex2fv) | Gives a vertex of the primitive between `_glBegin` and `_glEnd`. | SUB | _OFFSET | error 270 |
| [`_glVertex2i`](https://learn.microsoft.com/en-us/windows/win32/opengl/glvertex2i) | Gives a vertex of the primitive between `_glBegin` and `_glEnd`. | SUB | LONG, LONG | error 270 |
| [`_glVertex2iv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glvertex2iv) | Gives a vertex of the primitive between `_glBegin` and `_glEnd`. | SUB | _OFFSET | error 270 |
| [`_glVertex2s`](https://learn.microsoft.com/en-us/windows/win32/opengl/glvertex2s) | Gives a vertex of the primitive between `_glBegin` and `_glEnd`. | SUB | INTEGER, INTEGER | error 270 |
| [`_glVertex2sv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glvertex2sv) | Gives a vertex of the primitive between `_glBegin` and `_glEnd`. | SUB | _OFFSET | error 270 |
| [`_glVertex3d`](https://learn.microsoft.com/en-us/windows/win32/opengl/glvertex3d) | Gives a vertex of the primitive between `_glBegin` and `_glEnd`. | SUB | DOUBLE, DOUBLE, DOUBLE | error 270 |
| [`_glVertex3dv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glvertex3dv) | Gives a vertex of the primitive between `_glBegin` and `_glEnd`. | SUB | _OFFSET | error 270 |
| [`_glVertex3f`](https://learn.microsoft.com/en-us/windows/win32/opengl/glvertex3f) | Gives a vertex of the primitive between `_glBegin` and `_glEnd`. | SUB | SINGLE, SINGLE, SINGLE | error 270 |
| [`_glVertex3fv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glvertex3fv) | Gives a vertex of the primitive between `_glBegin` and `_glEnd`. | SUB | _OFFSET | error 270 |
| [`_glVertex3i`](https://learn.microsoft.com/en-us/windows/win32/opengl/glvertex3i) | Gives a vertex of the primitive between `_glBegin` and `_glEnd`. | SUB | LONG, LONG, LONG | error 270 |
| [`_glVertex3iv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glvertex3iv) | Gives a vertex of the primitive between `_glBegin` and `_glEnd`. | SUB | _OFFSET | error 270 |
| [`_glVertex3s`](https://learn.microsoft.com/en-us/windows/win32/opengl/glvertex3s) | Gives a vertex of the primitive between `_glBegin` and `_glEnd`. | SUB | INTEGER, INTEGER, INTEGER | error 270 |
| [`_glVertex3sv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glvertex3sv) | Gives a vertex of the primitive between `_glBegin` and `_glEnd`. | SUB | _OFFSET | error 270 |
| [`_glVertex4d`](https://learn.microsoft.com/en-us/windows/win32/opengl/glvertex4d) | Gives a vertex of the primitive between `_glBegin` and `_glEnd`. | SUB | DOUBLE, DOUBLE, DOUBLE, DOUBLE | error 270 |
| [`_glVertex4dv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glvertex4dv) | Gives a vertex of the primitive between `_glBegin` and `_glEnd`. | SUB | _OFFSET | error 270 |
| [`_glVertex4f`](https://learn.microsoft.com/en-us/windows/win32/opengl/glvertex4f) | Gives a vertex of the primitive between `_glBegin` and `_glEnd`. | SUB | SINGLE, SINGLE, SINGLE, SINGLE | error 270 |
| [`_glVertex4fv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glvertex4fv) | Gives a vertex of the primitive between `_glBegin` and `_glEnd`. | SUB | _OFFSET | error 270 |
| [`_glVertex4i`](https://learn.microsoft.com/en-us/windows/win32/opengl/glvertex4i) | Gives a vertex of the primitive between `_glBegin` and `_glEnd`. | SUB | LONG, LONG, LONG, LONG | error 270 |
| [`_glVertex4iv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glvertex4iv) | Gives a vertex of the primitive between `_glBegin` and `_glEnd`. | SUB | _OFFSET | error 270 |
| [`_glVertex4s`](https://learn.microsoft.com/en-us/windows/win32/opengl/glvertex4s) | Gives a vertex of the primitive between `_glBegin` and `_glEnd`. | SUB | INTEGER, INTEGER, INTEGER, INTEGER | error 270 |
| [`_glVertex4sv`](https://learn.microsoft.com/en-us/windows/win32/opengl/glvertex4sv) | Gives a vertex of the primitive between `_glBegin` and `_glEnd`. | SUB | _OFFSET | error 270 |
| [`_glVertexPointer`](https://learn.microsoft.com/en-us/windows/win32/opengl/glvertexpointer) | Sets the array of vertices that array drawing reads. | SUB | LONG, _UNSIGNED LONG, LONG, _OFFSET | error 270 |
| [`_glViewport`](https://learn.microsoft.com/en-us/windows/win32/opengl/glviewport) | Sets the viewport: the rectangle of the window that drawing maps to. | SUB | LONG, LONG, LONG, LONG | error 270 |
<!-- end generated -->

## Availability

<!-- begin generated: availability -->
Supported. The one program that uses it compiles (a call-site program, an example or a probe).
<!-- end generated -->

## Example

<!-- begin generated: example:_gl_1 -->
```qb64
' A console program shows no window, so the runtime never calls SUB _GL.
DIM SHARED frames AS LONG
_DELAY 0.2
PRINT "Frames drawn in a console program:"; frames
PRINT "_GL_COLOR_BUFFER_BIT is"; _GL_COLOR_BUFFER_BIT
END

SUB _GL
    frames = frames + 1
END SUB
```

Output:

```text
Frames drawn in a console program: 0 
_GL_COLOR_BUFFER_BIT is 16384 

Press any key to continue
```
<!-- end generated -->

## See also

[`_GLRENDER`](_glrender.md), [`_DISPLAYORDER`](_displayorder.md), [`_DEPTHBUFFER`](_depthbuffer.md), [`SUB`](sub.md).
