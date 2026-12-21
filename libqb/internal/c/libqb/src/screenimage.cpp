// _SCREENIMAGE: func__screenimage copies the desktop, or a rectangle of it, into a new 32-bit image. Only
// generated code calls it (its declaration is in qbx.cpp), so build.mk links it only into a program built with
// DEP_SCREENIMAGE. QB64pe's code from libqb-cpp\screen-capture.cpp, moved unchanged (QB64Rust, OpenSpec change
// libqb-flags-out, D4).

#include "libqb-common.h"

#include "graphics.h"
#include "window.h"

#include <cstdint>

#ifdef QB64_WINDOWS
#    include <windows.h>
#endif

// libqb.cpp's short names of the types (os.h), which this code is written with.
using int32 = int32_t;

void sub__setalpha(int32 a, uint32_t c, uint32_t c2, int32 i, int32 passed);

int32 func__screenimage(int32 x1, int32 y1, int32 x2, int32 y2, int32 passed) {

#ifdef QB64_WINDOWS

    static int32 init = 0;
    static int32 x, y; // the desktop's size, read on the first call
    int32 w, h;

    static HWND hwnd;
    static RECT rect;
    static HDC hdc;

    if (!init) {
        hwnd = GetDesktopWindow();
        GetWindowRect(hwnd, &rect);
        x = rect.right - rect.left;
        y = rect.bottom - rect.top;
    }

    hdc = GetDC(NULL);

    static HDC hdc2 = NULL;
    static HBITMAP bitmap;
    static int32 bx, by; // the size of bitmap, kept with hdc2 between calls

    if (passed) {
        if (x1 < 0)
            x1 = 0;
        if (y1 < 0)
            y1 = 0;
        if (x2 > x - 1)
            x2 = x - 1;
        if (y2 > y - 1)
            y2 = y - 1;
        w = x2 - x1 + 1;
        h = y2 - y1 + 1;
    } else {
        x1 = 0;
        x2 = x - 1;
        y1 = 0;
        y2 = y - 1;
        w = x;
        h = y;
    }

    if (hdc2) {
        if ((w != bx) || (h != by)) {
            DeleteObject(bitmap);
            ReleaseDC(NULL, hdc2);
            hdc2 = CreateCompatibleDC(hdc);
            bitmap = CreateCompatibleBitmap(hdc, w, h);
            bx = w;
            by = h;
            SelectObject(hdc2, bitmap);
        }
    } else {
        hdc2 = CreateCompatibleDC(hdc);
        bitmap = CreateCompatibleBitmap(hdc, w, h);
        bx = w;
        by = h;
        SelectObject(hdc2, bitmap);
    }

    init = 1;

    BitBlt(hdc2, 0, 0, w, h, hdc, x1, y1, SRCCOPY);

    static BITMAPINFOHEADER bi;
    bi.biSize = sizeof(BITMAPINFOHEADER);
    bi.biWidth = w;
    bi.biHeight = -h; // A bottom-up DIB is specified by setting the height to a positive number, while a top-down DIB is specified by setting the height to a
                      // negative number. The bitmap color table will be appended to the BITMAPINFO structure.
    bi.biPlanes = 1;
    bi.biBitCount = 32;
    bi.biCompression = BI_RGB;
    bi.biSizeImage = 0;
    bi.biXPelsPerMeter = 0;
    bi.biYPelsPerMeter = 0;
    bi.biClrUsed = 0;
    bi.biClrImportant = 0;

    int32 i, i2;
    i2 = func__dest();
    i = func__newimage(w, h, 32, 1);
    sub__dest(i);

    GetDIBits(hdc2, bitmap, 0, h, write_page->offset, (BITMAPINFO *)&bi, DIB_RGB_COLORS);
    sub__setalpha(255, NULL, NULL, NULL, 0);
    sub__dest(i2);

    ReleaseDC(NULL, hdc);
    return i;
#else
    // GLFW_TODO: Implement screenimage for other platforms
    return func__newimage(func__desktopwidth(), func__desktopheight(), 32, 1);
#endif
}
