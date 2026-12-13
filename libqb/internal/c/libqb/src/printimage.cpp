// _PRINTIMAGE with the printer: sub__printimage prints an image on the default printer, stretched to the page.
// Generated code calls it (its declaration is in qbx.cpp), and so do LPRINT's code in text-output.cpp and
// libqb.cpp, in every program. build.mk links this object into a program built with DEP_PRINTER and
// printimage-stub.o into the others. QB64pe's code from libqb-cpp\screen-capture.cpp, moved unchanged (QB64Rust,
// OpenSpec change libqb-flags-out, D4).

#include "libqb-common.h"

#include "error_handle.h"
#include "graphics.h"
#include "printer.h"

#include <cstdint>
#include <cstdlib>

#ifdef QB64_WINDOWS
#    include <windows.h>

#    include <winspool.h>
#endif

// libqb.cpp's short names of the types (os.h), which this code is written with.
using int32 = int32_t;
using uint32 = uint32_t;

void sub__dontblend(int32 i, int32 passed);

void sub__printimage(int32_t i) {

#ifdef QB64_WINDOWS

    static LPSTR szPrinterName = NULL;
    DWORD dwNameLen;
    HDC dc;
    DOCINFOA di;
    uint32 w, h;
    int32 x, y;
    int32 i2;
    BITMAPFILEHEADER bmfHeader;
    BITMAPINFOHEADER bi;
    img_struct *s, *s2;

    if (i >= 0) {
        validatepage(i);
        s = &img[page[i]];
    } else {
        x = -i;
        if (x >= nextimg) {
            error(258);
            return;
        }
        s = &img[x];
        if (!s->valid) {
            error(258);
            return;
        }
    }

    if (!szPrinterName)
        szPrinterName = (LPSTR)malloc(65536);
    dwNameLen = 65536;
    GetDefaultPrinterA(szPrinterName, &dwNameLen);
    if ((dc = CreateDCA("WINSPOOL", szPrinterName, NULL, NULL)) == NULL)
        goto failed;
    ZeroMemory(&di, sizeof(DOCINFO));
    di.cbSize = sizeof(DOCINFO);
    di.lpszDocName = "Document";
    if (StartDocA(dc, &di) <= 0) {
        DeleteDC(dc);
        goto failed;
    }
    if (StartPage(dc) <= 0) {
        EndDoc(dc);
        DeleteDC(dc);
        goto failed;
    }

    w = GetDeviceCaps(dc, HORZRES);
    h = GetDeviceCaps(dc, VERTRES);

    i2 = func__newimage(w, h, 32, 1);
    if (i2 == -1) {
        EndDoc(dc);
        DeleteDC(dc);
        goto failed;
    }
    s2 = &img[-i2];
    sub__dontblend(i2, 1);
    sub__putimage(NULL, NULL, NULL, NULL, i, i2, NULL, NULL, NULL, NULL, 8 + 32);

    ZeroMemory(&bi, sizeof(BITMAPINFOHEADER));

    bi.biSize = sizeof(BITMAPINFOHEADER);
    bi.biWidth = w;
    bi.biHeight = h;
    bi.biPlanes = 1;
    bi.biBitCount = 32;
    bi.biCompression = BI_RGB;
    bi.biSizeImage = 0;
    bi.biXPelsPerMeter = 0;
    bi.biYPelsPerMeter = 0;
    bi.biClrUsed = 0;
    bi.biClrImportant = 0;

    for (y = 0; y < h; y++) {
        SetDIBitsToDevice(dc, 0, y, w, 1, 0, 0, 0, 1, s2->offset32 + (y * w), (BITMAPINFO *)&bi, DIB_RGB_COLORS);
    }

    sub__freeimage(i2, 1);

    if (EndPage(dc) <= 0) {
        EndDoc(dc);
        DeleteDC(dc);
        goto failed;
    }
    if (EndDoc(dc) <= 0) {
        DeleteDC(dc);
        goto failed;
    }
    DeleteDC(dc);
failed:;
#endif
}
