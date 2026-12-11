// Tests of the network code (libqb/internal/c/libqb-cpp/network.cpp): _OPENCLIENT, _OPENHOST, _OPENCONNECTION,
// _CONNECTED and _CONNECTIONADDRESS, and PUT and GET on a connection. network.bas builds them with the sockets
// (DEPENDENCY_SOCKETS) and network_stub.bas without, so both sides of the file's #ifdefs are run.
//
// The checks that need no listening socket run everywhere. Their values were recorded from qb64pe.exe (the parity
// target, 16f629784e) on 2026-12-10, from the same calls in BASIC. A listening socket binds every interface, which
// makes Windows Defender Firewall ask the user, so the checks that listen run only when QB64RUST_ALLOW_NETWORK=1, as
// in the suites VM (docs/rules/testing.md).

#include "check.h"

#include <chrono>
#include <cstdlib>
#include <thread>

namespace network_test {

using namespace libqb_test;

#ifdef DEPENDENCY_SOCKETS
const bool sockets = true;
#else
const bool sockets = false;
#endif

// The result of an _OPEN function given info, and the error it raises.
void check_open(const char *name, int32_t (*open)(qbs *), const char *info, int32_t want, int32_t want_error) {
    qbs *s = string_of(info);
    int32_t got = open(s);
    CHECK_INT(name, got, want);
    CHECK_INT(name, take_error(), want_error);
    qbs_free(s);
}

// Info strings that are refused before any socket is opened: error 5 for a bad form, 0 for a port out of range.
void bad_arguments() {
    check_open("client: no port", func__openclient, "TCP/IP", 0, 5);
    check_open("client: UDP", func__openclient, "UDP:1:127.0.0.1", 0, 5);
    check_open("client: no address", func__openclient, "TCP/IP:80", 0, 5);
    check_open("host: no port", func__openhost, "TCP/IP", 0, 5);
    check_open("host: an address", func__openhost, "TCP/IP:1:2", 0, 5);
    check_open("host: port 70000", func__openhost, "TCP/IP:70000", 0, 0);
    check_open("host: port -1", func__openhost, "TCP/IP:-1", 0, 0);
}

// A connection that nothing listens for fails with 0 and no error; "tcp/ip" may be in lower case. Port 1 on the
// loopback address is refused at once (about 2 s on Windows, which tries again).
void refused_connection() {
    check_open("client: refused", func__openclient, "tcp/ip:1:127.0.0.1", 0, 0);
}

// Handles that are not open: _OPENCONNECTION raises 258, _CONNECTED and _CONNECTIONADDRESS raise 52.
void handles_not_open() {
    CHECK_INT("openconnection -5", func__openconnection(-5), 0);
    CHECK_INT("openconnection -5: error", take_error(), 258);
    CHECK_INT("openconnection 3", func__openconnection(3), 0);
    CHECK_INT("openconnection 3: error", take_error(), 258);
    CHECK_INT("connected -5", func__connected(-5), 0);
    CHECK_INT("connected -5: error", take_error(), 52);
    CHECK_INT("connected 5", func__connected(5), 0);
    CHECK_INT("connected 5: error", take_error(), 52);
    CHECK_TEXT("address -5", text(func__connectionaddress(-5)), "");
    CHECK_INT("address -5: error", take_error(), 52);
    CHECK_TEXT("address 5", text(func__connectionaddress(5)), "");
    CHECK_INT("address 5: error", take_error(), 52);
}

// Sends text on a connection, as PUT #h, , a$ does.
void put_text(int32_t handle, const std::string &s) {
    byte_element_struct element;
    qbs *q = string_of(s);
    sub_put2(handle, 0, byte_element((uint64_t)q->chr, q->len, &element), 0);
    qbs_free(q);
}

// Reads from a connection, as GET #h, , a$ does, until `want` characters have come or 5 s have passed.
std::string get_text(int32_t handle, size_t want) {
    std::string got;
    qbs *q = qbs_new(0, 0);
    for (int tries = 0; tries < 500 && got.size() < want; tries++) {
        sub_get2(handle, 0, q, 0);
        got += text(q);
        if (got.size() < want)
            std::this_thread::sleep_for(std::chrono::milliseconds(10));
    }
    qbs_free(q);
    return got;
}

// A host, a client of it on the loopback address, and the host's connection from the client: text both ways,
// _CONNECTED, _CONNECTIONADDRESS, and _CONNECTED after the client closes.
void loopback() {
    const char *port = "47231";
    qbs *info = string_of(std::string("TCP/IP:") + port);
    int32_t host = func__openhost(info);
    qbs_free(info);
    CHECK_INT("loopback: host error", take_error(), 0);
    if (host == 0) {
        fail("loopback", __LINE__, std::string("_OPENHOST could not listen on port ") + port);
        return;
    }
    CHECK_INT("loopback: host connected", func__connected(host), -1);

    info = string_of(std::string("TCP/IP:") + port + ":127.0.0.1");
    int32_t client = func__openclient(info);
    qbs_free(info);
    CHECK_INT("loopback: client error", take_error(), 0);
    if (client == 0) {
        fail("loopback", __LINE__, "_OPENCLIENT could not connect");
        sub_close(host, 1);
        return;
    }

    int32_t connection = 0;
    for (int tries = 0; tries < 500 && connection == 0; tries++) {
        connection = func__openconnection(host);
        if (connection == 0)
            std::this_thread::sleep_for(std::chrono::milliseconds(10));
    }
    CHECK_INT("loopback: openconnection error", take_error(), 0);
    if (connection == 0) {
        fail("loopback", __LINE__, "_OPENCONNECTION had no connection after 5 s");
        sub_close(client, 1);
        sub_close(host, 1);
        return;
    }
    CHECK_INT("loopback: no second connection", func__openconnection(host), 0);

    CHECK_INT("loopback: client connected", func__connected(client), -1);
    CHECK_INT("loopback: connection connected", func__connected(connection), -1);
    CHECK_TEXT("loopback: client address", text(func__connectionaddress(client)),
               std::string("TCP/IP:") + port + ":127.0.0.1");
    std::string address = text(func__connectionaddress(connection));
    CHECK_INT("loopback: connection address starts TCP/IP:", address.rfind("TCP/IP:", 0), 0);
    CHECK_INT("loopback: connection address ends :127.0.0.1",
              address.size() >= 10 && address.compare(address.size() - 10, 10, ":127.0.0.1") == 0, 1);

    put_text(client, "hello");
    CHECK_TEXT("loopback: client to host", get_text(connection, 5), "hello");
    std::string bytes("a\0b\xff", 4);
    put_text(connection, bytes);
    CHECK_TEXT("loopback: host to client, any byte", get_text(client, 4), bytes);
    CHECK_INT("loopback: errors", take_error(), 0);

    sub_close(client, 1);
    int32_t connected = -1;
    qbs *ignored = qbs_new(0, 0);
    for (int tries = 0; tries < 500 && connected != 0; tries++) {
        sub_get2(connection, 0, ignored, 0); // a read is what finds that the other end closed
        connected = func__connected(connection);
        if (connected != 0)
            std::this_thread::sleep_for(std::chrono::milliseconds(10));
    }
    qbs_free(ignored);
    CHECK_INT("loopback: connection after the client closed", connected, 0);
    sub_close(connection, 1);
    sub_close(host, 1);
    CHECK_INT("loopback: close errors", take_error(), 0);
}

// Without the sockets every open fails with 0, as a refused one does; the bad forms still raise error 5.
void stubs() {
    check_open("stub: client", func__openclient, "TCP/IP:1:127.0.0.1", 0, 0);
    check_open("stub: host", func__openhost, "TCP/IP:47231", 0, 0);
}

} // namespace network_test

int32_t network_tests() {
    using namespace network_test;
    printf("network: %s the sockets\n", sockets ? "with" : "without");
    bad_arguments();
    handles_not_open();
    if (sockets) {
        refused_connection();
        const char *allow = getenv("QB64RUST_ALLOW_NETWORK");
        if (allow && strcmp(allow, "1") == 0)
            loopback();
        else
            printf("network: the loopback checks listen, so they run only with QB64RUST_ALLOW_NETWORK=1\n");
    } else {
        stubs();
    }
    return libqb_test::finish("network");
}
