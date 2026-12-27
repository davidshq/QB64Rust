// Tests of the network code (libqb/internal/c/libqb/src/network.cpp): _OPENCLIENT, _OPENHOST, _OPENCONNECTION,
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
    check_open("client: empty", func__openclient, "", 0, 5);
    check_open("client: four parts", func__openclient, "TCP/IP:1:2:3", 0, 5);
    check_open("client: QB64IDE", func__openclient, "QB64IDE:1:127.0.0.1", 0, 5);
    check_open("client: port 70000", func__openclient, "TCP/IP:70000:127.0.0.1", 0, 0);
    check_open("client: port -1", func__openclient, "TCP/IP:-1:127.0.0.1", 0, 0);
}

// HTTP in a program without $UNSTABLE:HTTP, as both test programs are: a URL fails with 0, with the "HTTP:" before
// it or alone, and "HTTP" with no colon raises error 5. A host takes no URL. Recorded from qb64pe.exe on 2026-12-11,
// as the five checks above and the host name below.
void http_without_the_library() {
    check_open("http: no colon", func__openclient, "HTTP", 0, 5);
    check_open("https: no colon", func__openclient, "https", 0, 5);
    check_open("http: prefix and URL", func__openclient, "HTTP:http://127.0.0.1:1/", 0, 0);
    check_open("http: URL alone", func__openclient, "http://127.0.0.1:1/", 0, 0);
    check_open("http: host", func__openhost, "HTTP:http://127.0.0.1:1/", 0, 5);
}

// A call made while an error is pending does nothing and gives 0 or "", and the error stays.
void pending_error() {
    qbs *info = string_of("TCP/IP:1:127.0.0.1");
    error(5);
    CHECK_INT("pending error: openclient", func__openclient(info), 0);
    CHECK_INT("pending error: openhost", func__openhost(info), 0);
    CHECK_INT("pending error: openconnection", func__openconnection(-5), 0);
    CHECK_INT("pending error: connected", func__connected(-5), 0);
    CHECK_TEXT("pending error: address", text(func__connectionaddress(-5)), "");
    CHECK_INT("pending error: error", take_error(), 5);
    qbs_free(info);
}

// A connection that nothing listens for fails with 0 and no error; "tcp/ip" may be in lower case. Port 1 on the
// loopback address is refused at once (about 2 s on Windows, which tries again).
void refused_connection() {
    check_open("client: refused", func__openclient, "tcp/ip:1:127.0.0.1", 0, 0);
    // A name that cannot be a host's: the lookup fails at once.
    check_open("client: no such host", func__openclient, "TCP/IP:80:no such host", 0, 0);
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
    // The address of a host ends in _WHATISMYIP$, which asks a web service and gives "" without $UNSTABLE:HTTP.
#ifdef QB64_WINDOWS
    CHECK_TEXT("loopback: host address", text(func__connectionaddress(host)),
               std::string("TCP/IP:") + port + ":127.0.0.1");
#else
    // On Linux the service is asked, so the address is the machine's public one, or 127.0.0.1 when there is no answer.
    // A failure does not print it.
    const std::string host_address = text(func__connectionaddress(host)), start = std::string("TCP/IP:") + port + ":";
    CHECK_INT("loopback: host address", host_address.size() > start.size() && host_address.compare(0, start.size(), start) == 0, 1);
#endif
    info = string_of(std::string("TCP/IP:") + port);
    CHECK_INT("loopback: a second host on the port", func__openhost(info), 0);
    qbs_free(info);
    CHECK_INT("loopback: a second host on the port: error", take_error(), 0);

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
    CHECK_INT("loopback: openconnection of a client", func__openconnection(client), 0);
    CHECK_INT("loopback: openconnection of a client: error", take_error(), 258);

    CHECK_INT("loopback: client connected", func__connected(client), -1);
    CHECK_INT("loopback: connection connected", func__connected(connection), -1);
    CHECK_TEXT("loopback: client address", text(func__connectionaddress(client)),
               std::string("TCP/IP:") + port + ":127.0.0.1");
    std::string address = text(func__connectionaddress(connection));
    CHECK_INT("loopback: connection address starts TCP/IP:", address.rfind("TCP/IP:", 0), 0);
    CHECK_INT("loopback: connection address ends :127.0.0.1",
              address.size() >= 10 && address.compare(address.size() - 10, 10, ":127.0.0.1") == 0, 1);

    qbs *nothing = qbs_new(0, 0);
    sub_get2(connection, 0, nothing, 0);
    CHECK_TEXT("loopback: a read with nothing sent", text(nothing), "");
    qbs_free(nothing);
    CHECK_INT("loopback: still connected after it", func__connected(connection), -1);

    put_text(client, "hello");
    CHECK_TEXT("loopback: client to host", get_text(connection, 5), "hello");
    // More than the 1024 bytes a stream's buffer starts with, all arrived before the first read, so it must grow.
    std::string longer;
    for (int i = 0; i < 5000; i++)
        longer += (char)('a' + i % 26);
    put_text(client, longer);
    std::this_thread::sleep_for(std::chrono::milliseconds(300));
    CHECK_TEXT("loopback: 5000 bytes", get_text(connection, longer.size()), longer);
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
    // Sends to the closed client fail inside libqb; the program sees no error.
    for (int tries = 0; tries < 5; tries++) {
        put_text(connection, "late");
        std::this_thread::sleep_for(std::chrono::milliseconds(20));
    }
    CHECK_INT("loopback: sends after the client closed: error", take_error(), 0);
    CHECK_INT("loopback: sends after the client closed: connected", func__connected(connection), 0);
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
    http_without_the_library();
    pending_error();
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
