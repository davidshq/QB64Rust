
#include "libqb-common.h"

#include <string.h>
#include <stdlib.h>
#include <string>
#include <unwind.h>

#include "logging.h"
#include "logging_private.h"

std::optional<std::string> libqb_log_resolve_qb64_symbol(const char *symbol) {
    // QB64Rust: without the C++ types, which only some systems' symbols carry here (qb64rust-demangle.cpp).
    std::string name(symbol, strcspn(symbol, "("));
    symbol = name.c_str();

    const char *qbsym = nullptr;

    if (strncmp(symbol, "SUB_", 4) == 0)
        qbsym = symbol + 4;
    else if (strncmp(symbol, "FUNC_", 5) == 0)
        qbsym = symbol + 5;

    if (name == "QBMAIN")
        return "Main QB64 code";

    if (!qbsym)
        return std::nullopt;

    std::string ret = qbsym;

    return ret + " (QB64)";
}
