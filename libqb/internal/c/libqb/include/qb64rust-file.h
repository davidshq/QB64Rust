// QB64Rust's own file, not QB64pe's.
// A binary file for OPEN outside Windows, BSAVE, BLOAD and SoundFonts (OpenSpec change libqb-without-streams, design
// D1). It is over the C library's FILE, since the C++ library's streams bring its locale code into every program, and
// since those of LLVM's libc++ (the web, macOS) go to the wrong place when reads and writes alternate. Only GNU's
// libstdc++ on Linux keeps std::fstream, as QB64pe has it: programs load it from the system, and with FILE, GET and PUT
// in turn took about 30% longer there.
#pragma once

#include <cstddef> // also says which C++ library this is
#include <cstdint>
#if defined(_WIN32) || !defined(__GLIBCXX__)
#    define QB64RUST_FILE_C
#    include <cstdio>
#    ifndef _WIN32
#        include <sys/types.h>
#        include <unistd.h>
#    endif
#else
#    include <cstring>
#    include <fstream>
#endif

class qb64rust_file {
#ifdef QB64RUST_FILE_C
    enum class last_op { none, read, write };

    FILE *handle = nullptr;
    last_op last = last_op::none;
    bool error = false;

    // C wants a seek between a read and a write of one file.
    void turn_to(last_op next) {
        if (last != last_op::none && last != next)
            seek(tell());
        last = next;
    }

    // A file that cannot move, such as a serial port, goes on where it is, and that is no error.
    void move(int64_t offset, int whence) {
        if (!handle)
            return;
#    ifdef _WIN32
        _fseeki64(handle, offset, whence);
#    else
        static_assert(sizeof(off_t) == 8, "files over 2 GB need a 64-bit off_t");
        // What was read ahead is dropped, so that the next read sees what another handle wrote.
        fflush(handle);
#        ifdef __APPLE__
        // fflush keeps it there. A pipe or a serial port could not read it again, so it stays.
        if (lseek(fileno(handle), 0, SEEK_CUR) != -1)
            fpurge(handle);
#        endif
        fseeko(handle, offset, whence);
#    endif
        last = last_op::none;
    }
#else
    std::fstream stream;
#endif

  public:
    qb64rust_file() = default;
    qb64rust_file(const qb64rust_file &) = delete;
    qb64rust_file &operator=(const qb64rust_file &) = delete;
    ~qb64rust_file() {
        close();
    }

    // Opens the file with a mode of fopen: "rb", "r+b", "wb", "w+b" or "ab". False when it could not be opened.
    bool open(const char *name, const char *mode) {
        close();
#ifdef QB64RUST_FILE_C
        handle = fopen(name, mode);
#else
        // The C++ standard defines a stream's modes by these of fopen.
        bool both = strchr(mode, '+') != nullptr;
        std::ios::openmode m = std::ios::binary;
        if (mode[0] == 'r' || both)
            m |= std::ios::in;
        if (mode[0] != 'r' || both)
            m |= std::ios::out;
        if (mode[0] == 'w')
            m |= std::ios::trunc;
        if (mode[0] == 'a')
            m |= std::ios::app;
        stream.open(name, m);
#endif
        return is_open();
    }

    bool is_open() const {
#ifdef QB64RUST_FILE_C
        return handle != nullptr;
#else
        return stream.is_open();
#endif
    }

    void close() {
#ifdef QB64RUST_FILE_C
        if (handle)
            fclose(handle);
        handle = nullptr;
        last = last_op::none;
        error = false;
#else
        if (stream.is_open())
            stream.close();
        stream.clear();
#endif
    }

    // Reads up to size bytes and gives the number read, which is less at the end of the file.
    size_t read(void *data, size_t size) {
#ifdef QB64RUST_FILE_C
        if (!handle)
            return 0;
        turn_to(last_op::read);
        size_t count = fread(data, 1, size, handle);
        if (count != size && ferror(handle))
            error = true;
        return count;
#else
        stream.read((char *)data, size);
        return stream.gcount();
#endif
    }

    void write(const void *data, size_t size) {
#ifdef QB64RUST_FILE_C
        if (!handle)
            return;
        turn_to(last_op::write);
        if (fwrite(data, 1, size, handle) != size)
            error = true;
#else
        stream.write((const char *)data, size);
#endif
    }

    // Moves to a position from the start of the file, which may be past its end.
    void seek(int64_t position) {
#ifdef QB64RUST_FILE_C
        move(position, SEEK_SET);
#else
        stream.seekg(position); // a file stream has one position, for reads and writes
#endif
    }

    // Moves over size bytes. A size below 1 moves nowhere.
    void skip(int64_t size) {
        if (size > 0)
            seek(tell() + size);
    }

    // The position from the start of the file, or -1.
    int64_t tell() {
#ifdef QB64RUST_FILE_C
        if (!handle)
            return -1;
#    ifdef _WIN32
        return _ftelli64(handle);
#    else
        return ftello(handle);
#    endif
#else
        return stream.tellg();
#endif
    }

    // Moves to the end of the file and gives its size in bytes, or -1.
    int64_t seek_end() {
#ifdef QB64RUST_FILE_C
        move(0, SEEK_END);
#else
        stream.seekg(0, std::ios::end);
#endif
        return tell();
    }

    // Whether a read or a write has failed since the file was opened or clear was called. The end of the file is not a
    // failure.
    bool failed() const {
#ifdef QB64RUST_FILE_C
        return error;
#else
        return stream.bad(); // the end of a file sets a stream's fail flag, so only this one counts
#endif
    }

    void clear() {
#ifdef QB64RUST_FILE_C
        error = false;
        if (handle)
            clearerr(handle);
#else
        stream.clear();
#endif
    }
};
