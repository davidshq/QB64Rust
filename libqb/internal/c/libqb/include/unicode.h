#pragma once

#include <cstdint>
#include <string>
#include <vector>

#include "qb64rust-utf8.h"

// Forward declaration from libqb.cpp
extern uint16_t codepage437_to_unicode16[];

/// @brief A class that manages conversions between various encodings (UTF-8, UTF-16, UTF-32, CP437).
class Unicode {
    // Internal reusable UTF-32 buffer
    std::u32string string;

  public:
    Unicode() = default;
    Unicode(const Unicode &) = delete;
    Unicode &operator=(const Unicode &) = delete;
    Unicode(Unicode &&) noexcept = default;
    Unicode &operator=(Unicode &&) noexcept = default;

    /// @brief Converts a code page 437 byte string to UTF-32.
    [[nodiscard]] size_t ConvertCP437(const uint8_t *str, size_t len) noexcept {
        string.resize(len);
        for (size_t i = 0; i < len; i++) {
            string[i] = codepage437_to_unicode16[str[i]];
        }
        return string.size();
    }

    // QB64Rust: QB64pe uses std::wstring_convert, which brings the C++ library's locale code into the program. The
    // rule is libc++'s on every platform: text with any invalid part, or cut off inside a character, gives no
    // characters (DIVERGENCES-QB64PE.md D-107).

    /// @brief Converts UTF-8 byte string to UTF-32.
    [[nodiscard]] size_t ConvertUTF8(const uint8_t *str, size_t len) {
        string.clear();
        for (size_t i = 0; i < len;) {
            int32_t step;
            uint32_t cp = qb64rust_utf8_next(str, (int32_t)len, (int32_t)i, &step);
            // An invalid byte gives 65533 and a step of 1. A 65533 in the text itself takes 3 bytes.
            if (cp == 65533 && step == 1) {
                string.clear();
                break;
            }
            string.push_back(cp);
            i += step;
        }
        return string.size();
    }

    /// @brief Converts UTF-16 (LE/BE) byte string to UTF-32.
    [[nodiscard]] size_t ConvertUTF16(const uint8_t *str, size_t len) {
        string.clear();
        if (len % 2)
            return 0;

        bool hasLEBOM = len >= 2 && str[0] == 0xFF && str[1] == 0xFE;
        bool hasBEBOM = len >= 2 && str[0] == 0xFE && str[1] == 0xFF;
        auto unit = [&](size_t i) -> char32_t { return hasBEBOM ? str[i] << 8 | str[i + 1] : str[i + 1] << 8 | str[i]; };

        for (size_t i = hasLEBOM || hasBEBOM ? 2 : 0; i < len; i += 2) {
            char32_t cp = unit(i);
            if (cp >= 0xD800 && cp <= 0xDFFF) {
                // A high surrogate must come first, and a low one after it.
                char32_t low = i + 2 < len ? unit(i + 2) : 0;
                if (cp >= 0xDC00 || low < 0xDC00 || low > 0xDFFF) {
                    string.clear();
                    break;
                }
                cp = 0x10000 + ((cp - 0xD800) << 10) + (low - 0xDC00);
                i += 2;
            }
            string.push_back(cp);
        }
        return string.size();
    }

    /// @brief Returns the converted UTF-32 string.
    [[nodiscard]] const std::u32string &GetString() const noexcept {
        return string;
    }

    /// @brief Sets the internal UTF-32 string directly.
    void SetString(const std::u32string &str) {
        string = str;
    }

    /// @brief Sets the internal UTF-32 string to a single codepoint.
    void SetCodepoint(char32_t cp) {
        string.assign(1, cp);
    }

    /// @brief Converts the current UTF-32 string to CP437
    [[nodiscard]] std::string ToCP437() const noexcept {
        std::string out;
        out.reserve(string.size());
        for (char32_t cp : string) {
            bool found = false;
            for (int i = 0; i < 256; ++i) {
                if (codepage437_to_unicode16[i] == cp) {
                    out.push_back(static_cast<char>(i));
                    found = true;
                    break;
                }
            }
            if (!found)
                out.push_back('?'); // fallback for unmappable characters
        }
        return out;
    }
};
