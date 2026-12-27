// QB64Rust: the headers qbx.cpp includes before anything else (OpenSpec change qbx-precompiled-header). A build
// compiles them once into a precompiled header for each set of flags that can change them, and every program's
// qbx.cpp built with those flags reuses it. qbx.cpp includes this file first, so a build without the precompiled
// header (the wasm target) compiles the same text. A guard, not #pragma once: the precompiled header is made from
// a one-line header in the build's folder that includes this file, and the guard holds across both.
#ifndef QB64RUST_QBX_H
#define QB64RUST_QBX_H

#include "common.h"

// For the C++ of a program's DECLARE LIBRARY, which may use streams without including them, as common.h does in
// QB64pe. libqb itself uses none (OpenSpec change libqb-without-streams).
#include <fstream>
#include <iostream>

#include "array-copy.h"
#include "audio.h"
#include "bitops.h"
#include "clipboard.h"
#include "command.h"
#include "compression.h"
#include "console.h"
#include "datetime.h"
#include "encoding.h"
#include "environ.h"
#include "error_handle.h"
#include "event.h"
#include "extended_math.h"
#include "file-fields.h"
#include "filepath.h"
#include "filesystem.h"
#include "font.h"
#include "game_controller.h"
#include "graphics.h"
#include "gui.h"
#include "hashing.h"
#include "hexoctbin.h"
#include "image.h"
#include "key-events.h"
#include "keyboard.h"
#include "logging.h"
#include "memblock.h"
#include "mouse.h"
#include "printer.h"
#include "qb64rust-sub-gl.h"
#include "qbmath.h"
#include "qbs-mk-cv.h"
#include "qbs.h"
#include "rounding.h"
#include "shell.h"
#include "window.h"

#include <atomic>

#endif
