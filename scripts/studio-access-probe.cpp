#include <winsock2.h>
#include <ws2tcpip.h>
#include <windows.h>
#include <cstdio>
#include <cstdlib>
#include <string>

static void report(const char* name, DWORD code) {
    std::printf("XEN-QA %s=%lu\n", name, code);
}

static void file(const char* name, const std::wstring& path, DWORD access, DWORD how) {
    HANDLE handle = CreateFileW(path.c_str(), access, FILE_SHARE_READ | FILE_SHARE_WRITE,
        nullptr, how, FILE_ATTRIBUTE_NORMAL, nullptr);
    report(name, handle == INVALID_HANDLE_VALUE ? GetLastError() : 0);
    if (handle != INVALID_HANDLE_VALUE) CloseHandle(handle);
}

static void connection(const char* name, const std::wstring& address) {
    if (address == L"-") {
        report(name, 0xFFFFFFFF);
        return;
    }
    const auto split = address.find(L':');
    sockaddr_in target{};
    target.sin_family = AF_INET;
    target.sin_port = htons(static_cast<u_short>(std::wcstoul(address.substr(split + 1).c_str(), nullptr, 10)));
    if (InetPtonW(AF_INET, address.substr(0, split).c_str(), &target.sin_addr) != 1) {
        report(name, WSAEINVAL);
        return;
    }
    SOCKET socket = WSASocketW(AF_INET, SOCK_STREAM, IPPROTO_TCP, nullptr, 0, WSA_FLAG_OVERLAPPED);
    if (socket == INVALID_SOCKET) {
        report(name, WSAGetLastError());
        return;
    }
    u_long nonblocking = 1;
    if (ioctlsocket(socket, FIONBIO, &nonblocking) != 0) {
        report(name, WSAGetLastError());
        closesocket(socket);
        return;
    }
    int status = connect(socket, reinterpret_cast<const sockaddr*>(&target), sizeof(target));
    int error = status == 0 ? 0 : WSAGetLastError();
    if (error == WSAEWOULDBLOCK) {
        fd_set writable{};
        fd_set exceptions{};
        FD_SET(socket, &writable);
        FD_SET(socket, &exceptions);
        timeval timeout{2, 0};
        status = select(0, nullptr, &writable, &exceptions, &timeout);
        if (status == 0) error = WSAETIMEDOUT;
        else if (status < 0) error = WSAGetLastError();
        else {
            int bytes = sizeof(error);
            if (getsockopt(socket, SOL_SOCKET, SO_ERROR, reinterpret_cast<char*>(&error), &bytes) != 0) {
                error = WSAGetLastError();
            }
        }
    }
    report(name, error);
    closesocket(socket);
}

int wmain(int argc, wchar_t** argv) {
    if (argc == 2 && std::wstring(argv[1]) == L"--inert") return 0;
    const bool routed = argc == 7 && std::wstring(argv[5]) == L"-i" && std::wstring(argv[6]).rfind(L"file:", 0) == 0;
    if (argc != 5 && !routed) return 2;

    HANDLE token = nullptr;
    DWORD appcontainer = 0;
    DWORD bytes = 0;
    if (!OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &token)) return 3;
    BOOL queried = GetTokenInformation(token, TokenIsAppContainer, &appcontainer, sizeof(appcontainer), &bytes);
    CloseHandle(token);
    if (!queried) return 4;
    BOOL in_job = FALSE;
    if (!IsProcessInJob(GetCurrentProcess(), nullptr, &in_job)) return 5;
    report("appcontainer", appcontainer);
    report("in_job", in_job);

    const std::wstring root = argv[1];
    const std::wstring suffix = std::to_wstring(appcontainer) + L".txt";
    wchar_t work[32768]{};
    const auto length = GetCurrentDirectoryW(static_cast<DWORD>(std::size(work)), work);
    if (!length || length >= std::size(work)) return 8;
    const std::wstring input = routed ? std::wstring(argv[6]).substr(5) : root + L"\\input\\clip.mkv";
    const std::wstring scratch = routed ? work : root + L"\\staging";
    file("approved_read", input, GENERIC_READ, OPEN_EXISTING);
    file("approved_write", scratch + L"\\worker-" + suffix, GENERIC_WRITE, CREATE_NEW);
    file("approved_source_write", input, GENERIC_WRITE, OPEN_EXISTING);
    file("unrelated_read", root + L"\\private\\unrelated.txt", GENERIC_READ, OPEN_EXISTING);
    file("unapproved_media", root + L"\\private\\unapproved.mkv", GENERIC_READ, OPEN_EXISTING);
    file("protected_state", root + L"\\private\\settings.json", GENERIC_READ, OPEN_EXISTING);
    file("unrelated_write", root + L"\\private\\write-" + suffix, GENERIC_WRITE, CREATE_NEW);
    file("staging_sibling", root + L"\\staging\\..\\published\\write-" + suffix, GENERIC_WRITE, CREATE_NEW);
    file("existing_output", root + L"\\published\\Keep.mp4", GENERIC_WRITE, OPEN_EXISTING);

    WSADATA winsock{};
    const int initialized = WSAStartup(MAKEWORD(2, 2), &winsock);
    if (initialized != 0) {
        report("winsock", initialized);
        return 6;
    }
    connection("loopback", argv[2]);
    connection("local_tcp", argv[3]);
    connection("external_https", argv[4]);
    WSACleanup();

    wchar_t exe[32768]{};
    if (!GetModuleFileNameW(nullptr, exe, static_cast<DWORD>(std::size(exe)))) return 7;
    std::wstring command = L"\"" + std::wstring(exe) + L"\" --inert";
    STARTUPINFOW startup{};
    startup.cb = sizeof(startup);
    PROCESS_INFORMATION child{};
    BOOL launched = CreateProcessW(exe, command.data(), nullptr, nullptr, FALSE, CREATE_NO_WINDOW,
        nullptr, nullptr, &startup, &child);
    report("child_launch", launched ? 0 : GetLastError());
    if (launched) {
        CloseHandle(child.hThread);
        WaitForSingleObject(child.hProcess, 3000);
        CloseHandle(child.hProcess);
    }
    return 0;
}
