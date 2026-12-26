
libqb-objs-y += $(OBJ_LIBQB)/src/threading.o
libqb-objs-y += $(OBJ_LIBQB)/src/command.o
libqb-objs-y += $(OBJ_LIBQB)/src/file-fields.o
libqb-objs-y += $(OBJ_LIBQB)/src/filepath.o
libqb-objs-y += $(OBJ_LIBQB)/src/filesystem.o
libqb-objs-y += $(OBJ_LIBQB)/src/datetime.o
libqb-objs-y += $(OBJ_LIBQB)/src/error_handle.o
libqb-objs-y += $(OBJ_LIBQB)/src/gfs.o
libqb-objs-y += $(OBJ_LIBQB)/src/qblist.o
libqb-objs-y += $(OBJ_LIBQB)/src/keyboard.o
libqb-objs-y += $(OBJ_LIBQB)/src/mouse.o
libqb-objs-y += $(OBJ_LIBQB)/src/console.o
libqb-objs-y += $(OBJ_LIBQB)/src/key-events.o
libqb-objs-y += $(OBJ_LIBQB)/src/memblock.o
libqb-objs-y += $(OBJ_LIBQB)/src/qbs.o
libqb-objs-y += $(OBJ_LIBQB)/src/qbs_str.o
libqb-objs-y += $(OBJ_LIBQB)/src/qbs_cmem.o
libqb-objs-y += $(OBJ_LIBQB)/src/qbs_val.o
libqb-objs-y += $(OBJ_LIBQB)/src/string_functions.o
libqb-objs-y += $(OBJ_LIBQB)/src/qb64rust-utf8.o
libqb-objs-y += $(OBJ_LIBQB)/src/qb64rust-error-message.o
libqb-objs-y += $(OBJ_LIBQB)/src/qb64rust-demangle.o
# Linked only into a program that uses them (QB64Rust), so that a change to one keeps the pass key of every other
# program: the x86 emulator for CALL ABSOLUTE, PRINT USING, DRAW, graphics GET and PUT, the color functions
# (_RGB, _RED, ...), _MAPTRIANGLE with the HSB functions, array copy, MKI$ and CVI and their family, HEX$ and its
# family, _TOSTR$, ENVIRON, SHELL and console INPUT. Nothing in the rest of libqb calls any of them. The driver's OWN_PARTS
# (crates\driver\src\build.rs) names each flag.
libqb-objs-$(DEP_CALL_ABSOLUTE) += $(OBJ_LIBQB)/src/x86-emulator.o
libqb-objs-$(DEP_PRINT_USING) += $(OBJ_LIBQB)/src/print-using.o
libqb-objs-$(DEP_DRAW) += $(OBJ_LIBQB)/src/draw.o
libqb-objs-$(DEP_GRAPHICS_GET_PUT) += $(OBJ_LIBQB)/src/graphics-get-put.o
libqb-objs-$(DEP_COLORS) += $(OBJ_LIBQB)/src/colors.o
libqb-objs-$(DEP_GRAPHICS) += $(OBJ_LIBQB)/src/graphics.o
libqb-objs-$(DEP_ARRAY_COPY) += $(OBJ_LIBQB)/src/array-copy.o
libqb-objs-$(DEP_MK_CV) += $(OBJ_LIBQB)/src/qbs_mk_cv.o
libqb-objs-$(DEP_HEX_OCT_BIN) += $(OBJ_LIBQB)/src/hexoctbin.o
libqb-objs-$(DEP_TOSTR) += $(OBJ_LIBQB)/src/qbs__tostr.o
libqb-objs-$(DEP_ENVIRON) += $(OBJ_LIBQB)/src/environ.o
# SHELL and _SHELLHIDE, and CHAIN, which runs the chained program with SHELL on Windows (qbx.cpp).
libqb-objs-$(DEP_SHELL) += $(OBJ_LIBQB)/src/shell.o
# Console INPUT and LINE INPUT, and RANDOMIZE without a seed, which asks for one.
libqb-objs-$(DEP_INPUT) += $(OBJ_LIBQB)/src/input.o
# _SCREENIMAGE and _ICON, which only generated code calls, and _PRINTIMAGE, which LPRINT calls in every program:
# the printer with DEP_PRINTER, a stub that does nothing without it (QB64Rust, OpenSpec change libqb-flags-out).
libqb-objs-$(DEP_SCREENIMAGE) += $(OBJ_LIBQB)/src/screenimage.o
libqb-objs-$(DEP_ICON) += $(OBJ_LIBQB)/src/icon.o
libqb-objs-$(DEP_PRINTER) += $(OBJ_LIBQB)/src/printimage.o
libqb-objs-y$(DEP_PRINTER) += $(OBJ_LIBQB)/src/printimage-stub.o
# _PUTIMAGE, which the printer's _PRINTIMAGE calls too.
ifneq ($(filter y,$(DEP_PUTIMAGE) $(DEP_PRINTER)),)
libqb-objs-y += $(OBJ_LIBQB)/src/putimage.o
endif
libqb-objs-y += $(OBJ_LIBQB)/src/images.o
libqb-objs-y += $(OBJ_LIBQB)/src/fonts.o
libqb-objs-y += $(OBJ_LIBQB)/src/image-api.o
libqb-objs-y += $(OBJ_LIBQB)/src/display.o
libqb-objs-y += $(OBJ_LIBQB)/src/drawing.o
libqb-objs-y += $(OBJ_LIBQB)/src/file-get-put.o
libqb-objs-y += $(OBJ_LIBQB)/src/text-output.o
libqb-objs-y += $(OBJ_LIBQB)/src/files.o
libqb-objs-y += $(OBJ_LIBQB)/src/screen.o
# A program without a window links stand-ins for the window functions the rest of libqb names, and no GLFW
# (QB64Rust, OpenSpec change console-without-window).
libqb-objs-y$(DEP_CONSOLE_ONLY) += $(OBJ_LIBQB)/src/glut-emu.o
libqb-objs-$(DEP_CONSOLE_ONLY) += $(OBJ_LIBQB)/src/qb64rust-glut-console.o
libqb-objs-y$(DEP_CONSOLE_ONLY) += $(OBJ_LIBQB)/src/window-gui.o
libqb-objs-$(DEP_CONSOLE_ONLY) += $(OBJ_LIBQB)/src/window-console.o
# The hardware renderer is one source built two ways: with the OpenGL renderer for a program with a window, and with
# the hardware images' stubs for a program without one (QB64Rust, OpenSpec change libqb-flags-out).
libqb-objs-y$(DEP_CONSOLE_ONLY) += $(OBJ_LIBQB)/src/hardware-rendering.o
libqb-objs-$(DEP_CONSOLE_ONLY) += $(OBJ_LIBQB)/src/hardware-rendering-console.o

$(OBJ_LIBQB)/src/hardware-rendering-console.o: $(PATH_LIBQB)/src/hardware-rendering.cpp
	$(CXX) -O3 $(CXXFLAGS) -DDEPENDENCY_CONSOLE_ONLY -Wall -Wextra $< -c -o $@

libqb-objs-y += $(OBJ_LIBQB)/src/logging/logging.o
libqb-objs-y += $(OBJ_LIBQB)/src/logging/qb64pe_symbol.o
libqb-objs-y += $(OBJ_LIBQB)/src/logging/stacktrace.o
libqb-objs-y += $(OBJ_LIBQB)/src/logging/handlers/fp_handler.o

# Windows MinGW symbol resolution
libqb-objs-$(win) += $(OBJ_LIBQB)/src/logging/mingw/file.o
libqb-objs-$(win) += $(OBJ_LIBQB)/src/logging/mingw/pe.o
libqb-objs-$(win) += $(OBJ_LIBQB)/src/logging/mingw/pe_symtab.o
libqb-objs-$(win) += $(OBJ_LIBQB)/src/logging/mingw/symbol.o

# Unix symbol resolution
libqb-objs-$(unix) += $(OBJ_LIBQB)/src/logging/unix/symbol.o

libqb-objs-$(DEP_HTTP) += $(OBJ_LIBQB)/src/qb_http.o
# The byte buffer, which only qb_http.o uses (QB64Rust).
libqb-objs-$(DEP_HTTP) += $(OBJ_LIBQB)/src/buffer.o
libqb-objs-y$(DEP_HTTP) += $(OBJ_LIBQB)/src/qb_http-stub.o

# The network code is one source built two ways: with the sockets for a program that uses a network word, and
# without them (QB64Rust).
libqb-objs-$(DEP_SOCKETS) += $(OBJ_LIBQB)/src/network.o
libqb-objs-y$(DEP_SOCKETS) += $(OBJ_LIBQB)/src/network-stub.o

$(OBJ_LIBQB)/src/network-stub.o: $(PATH_LIBQB)/src/network.cpp
	$(CXX) -O3 $(CXXFLAGS) -Wall -Wextra $< -c -o $@

libqb-objs-y += $(OBJ_LIBQB)/src/threading-$(PLATFORM).o

libqb-objs-y$(DEP_CONSOLE_ONLY) += $(OBJ_LIBQB)/src/main-thread-gui.o
libqb-objs-$(DEP_CONSOLE_ONLY) += $(OBJ_LIBQB)/src/main-thread-console.o

$(OBJ_LIBQB)/src/%.o: $(PATH_LIBQB)/src/%.cpp
	$(CXX) -O3 $(CXXFLAGS) -Wall -Wextra $< -c -o $@

CLEAN_LIST += $(libqb-objs-y) $(libqb-objs-yy) $(libqb-objs-)
