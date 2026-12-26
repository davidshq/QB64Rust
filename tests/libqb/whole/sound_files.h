// Tests of sounds read from files and memory (sound_files.bas): the audio engine's file layer and its lengths and
// positions (libqb/internal/c/parts/audio/audio.cpp and framework.h), and the header checks of the RAD, MIDI, HVL and
// MOD loaders (parts/audio/extras/*_ma_vtable.cpp).
//
// The values are QB64Rust's own (DIVERGENCES-QB64PE.md D-127, QB64pe's fix 4fdccfd22): QB64pe at 16f629784e cannot
// open a file of 2 GB or more on Windows, and gives lengths and positions with a SINGLE's precision. The large file is
// sparse, so it takes next to no room on the disk. Two sounds are played, both silent. Without a sound device libqb
// opens no sound, and the checks are skipped with a line.

#include "check.h"
#include "datetime.h"
#include "parts/audio/framework.h"

#include <cmath>
#ifdef QB64_WINDOWS
#    include <windows.h>
#    include <winioctl.h>
#endif

namespace sound_files_test {
using namespace libqb_test;

const char *const FILE_NAME = "sound_files_test.tmp";

// The 44 bytes that start a WAV file: one channel, 8 bits.
inline std::string wav_header(uint32_t bytes, uint32_t rate) {
    std::string h;
    auto number = [&](uint32_t n, int size) {
        for (int i = 0; i < size; i++)
            h += (char)(n >> (8 * i));
    };
    h += "RIFF";
    number(36 + bytes, 4);
    h += "WAVEfmt ";
    number(16, 4);
    number(1, 2);
    number(1, 2);
    number(rate, 4);
    number(rate, 4);
    number(1, 2);
    number(8, 2);
    h += "data";
    number(bytes, 4);
    return h;
}

// Writes the file of size bytes: data, then zeros, without storing them, and tail at its end.
inline bool write_file(const std::string &data, const std::string &tail, uint64_t size) {
    FILE *f = fopen(FILE_NAME, "wb");
    if (!f)
        return false;
    bool ok = true;
#ifdef QB64_WINDOWS
    fclose(f);
    HANDLE h = CreateFileA(FILE_NAME, GENERIC_WRITE, 0, nullptr, OPEN_EXISTING, 0, nullptr);
    if (h == INVALID_HANDLE_VALUE)
        return false;
    DWORD done = 0;
    LARGE_INTEGER last;
    last.QuadPart = (LONGLONG)(size - tail.size());
    ok = DeviceIoControl(h, FSCTL_SET_SPARSE, nullptr, 0, nullptr, 0, &done, nullptr) &&
         WriteFile(h, data.data(), (DWORD)data.size(), &done, nullptr) && SetFilePointerEx(h, last, nullptr, FILE_BEGIN) &&
         WriteFile(h, tail.data(), (DWORD)tail.size(), &done, nullptr);
    CloseHandle(h);
#else
    ok = fwrite(data.data(), 1, data.size(), f) == data.size();
    ok = fseeko(f, (off_t)(size - tail.size()), SEEK_SET) == 0 && ok;
    ok = fwrite(tail.data(), 1, tail.size(), f) == tail.size() && ok;
    ok = fclose(f) == 0 && ok;
#endif
    return ok;
}

inline int32_t open_sound(const std::string &name, const char *how) {
    qbs *n = string_of(name), *r = string_of(how);
    int32_t handle = func__sndopen(n, r, 1);
    qbs_free(n);
    qbs_free(r);
    return handle;
}

// Whether got is want to a tenth of a millisecond. At 50000 seconds a SINGLE is up to 2 milliseconds off.
inline bool close_to(double got, double want) {
    return std::fabs(got - want) < 1e-4;
}

// A MOD file of one empty pattern: 64 rows of 6 ticks of 20 ms, 7.68 seconds.
inline std::string empty_mod() {
    std::string mod(1084 + 1024, '\0');
    mod.replace(0, 4, "test");
    mod[950] = 1;
    mod[951] = 127;
    mod.replace(1080, 4, "M.K.");
    return mod;
}

inline void lengths_are_doubles() {
    int32_t n = func__sndnew(800, 1, 16, 8000, 7);
    CHECK_INT("_SNDLEN of 800 frames at 8000 Hz is .1", func__sndlen(n) == 0.1, 1);
    sub__sndsetpos(n, 0.07);
    CHECK_INT("_SNDGETPOS after _SNDSETPOS .07 is .07", func__sndgetpos(n) == 0.07, 1);
    sub__sndclose(n);
}

// A limit of the whole length is ignored, so a sound that loops goes on: with the length as _SNDLEN gives it, and as
// a SINGLE variable holds it, which for .1 is above the length and for .7 below it.
inline void a_limit_of_the_length_is_ignored() {
    int32_t exact = func__sndnew(800, 1, 16, 8000, 7), single = func__sndnew(5600, 1, 16, 8000, 7);
    for (int32_t h : {exact, single}) {
        sub__sndvol(h, 0);
        sub__sndloop(h);
    }
    sub__sndlimit(exact, func__sndlen(exact));
    sub__sndlimit(single, (float)func__sndlen(single));
    sub__delay(1.2);
    CHECK_INT("_SNDLIMIT of _SNDLEN is ignored", func__sndplaying(exact), -1);
    CHECK_INT("_SNDLIMIT of _SNDLEN in a SINGLE is ignored", func__sndplaying(single), -1);
    sub__sndclose(exact);
    sub__sndclose(single);
}

inline void a_file_past_2_gb() {
    const uint32_t bytes = 2400000000u; // past 2^31, below the 2^32 a WAV can say
    const uint64_t size = 44 + (uint64_t)bytes;
    const std::string tail = "last";
    CHECK_INT("the large file is written", write_file(wav_header(bytes, 44100), tail, size), 1);
    // The functions the audio engine opens, seeks and tells a file with.
    FILE *f = AudioFile_Open64(FILE_NAME, "rb");
    char got[4] = {};
    if (f) {
        AudioFile_Seek64(f, (int64_t)(size - tail.size()), SEEK_SET);
        fread(got, 1, sizeof(got), f);
    }
    CHECK_INT("the bytes past 2^31 are read", std::string(got, sizeof(got)) == tail, 1);
    CHECK_INT("the position past 2^31 is told", f && AudioFile_Tell64(f) == (int64_t)size, 1);
    if (f)
        fclose(f);
    int32_t h = open_sound(FILE_NAME, "stream");
    CHECK_INT("a WAV of 2.4 GB opens", h > 0, 1);
    CHECK_INT("its _SNDLEN", close_to(func__sndlen(h), bytes / 44100.0), 1);
    sub__sndsetpos(h, 50000.5); // byte 2,205,022,094 of the file
    CHECK_INT("_SNDGETPOS past 2^31 bytes", close_to(func__sndgetpos(h), 50000.5), 1);
    sub__sndclose(h);
    int32_t copy = open_sound(FILE_NAME, "stream");
    CHECK_INT("it opens again", copy > 0, 1);
    sub__sndclose(copy);
}

inline void loaders_check_the_header() {
    const std::string zeros(2000, '\0');
    CHECK_INT("a MOD opens", open_sound(empty_mod(), "memory") > 0, 1);
    CHECK_INT("a MOD's _SNDLEN", std::fabs(func__sndlen(open_sound(empty_mod(), "memory")) - 7.68) < 0.1, 1);
    CHECK_INT("a MOD cut short in its header", open_sound(empty_mod().substr(0, 1000), "memory"), 0);
    CHECK_INT("a RAD file of an unknown version", open_sound("RAD by REALiTY!!\x55" + zeros, "memory"), 0);
    CHECK_INT("a RAD file of 10 bytes", open_sound("RAD by REA", "memory"), 0);
    CHECK_INT("an AHX file of an unknown version", open_sound("THX\x09" + zeros, "memory"), 0);
    CHECK_INT("a MIDI file with nothing after its name", open_sound("MThd", "memory"), 0);
    CHECK_INT("one byte", open_sound("M", "memory"), 0);
}

} // namespace sound_files_test

inline int32_t sound_files_tests() {
    using namespace sound_files_test;
    int32_t probe = func__sndnew(8, 1, 16, 8000, 7);
    if (probe > 0) {
        sub__sndclose(probe);
        lengths_are_doubles();
        a_limit_of_the_length_is_ignored();
        a_file_past_2_gb();
        loaders_check_the_header();
        CHECK_INT("no error is left", take_error(), 0);
    } else {
        printf("sound_files: no sound device, so nothing is checked\n");
    }
    return finish("sound_files");
}
