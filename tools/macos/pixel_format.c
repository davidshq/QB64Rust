// Asks macOS for the OpenGL pixel formats a QB64 window needs, with and without "accelerated" and 4x
// multisampling (openspec change m8-macos, task 1.3). GLFW's macOS code always asks for an accelerated
// renderer (nsgl_context.m, NSOpenGLPFAAccelerated), and libqb asks for 4 samples; on a GitHub macOS runner
// no window could be made. This prints the renderers the machine has, then for each of the four requests
// whether a pixel format is found and, if so, which renderer draws (GL_RENDERER, GL_VERSION).
//
// Build and run: clang -o pixel_format tools/macos/pixel_format.c -framework OpenGL && ./pixel_format
#define GL_SILENCE_DEPRECATION
#include <OpenGL/OpenGL.h>
#include <OpenGL/gl.h>
#include <stdio.h>

static void list_renderers(void) {
    CGLRendererInfoObj info;
    GLint count = 0;
    CGLError err = CGLQueryRendererInfo(0xFFFFFFFF, &info, &count);
    if (err != kCGLNoError) {
        printf("renderers: CGLQueryRendererInfo failed: %s\n", CGLErrorString(err));
        return;
    }
    printf("renderers: %d\n", count);
    for (GLint i = 0; i < count; i++) {
        GLint id = 0, accelerated = 0, online = 0;
        CGLDescribeRenderer(info, i, kCGLRPRendererID, &id);
        CGLDescribeRenderer(info, i, kCGLRPAccelerated, &accelerated);
        CGLDescribeRenderer(info, i, kCGLRPOnline, &online);
        printf("  renderer 0x%08x accelerated=%d online=%d\n", id, accelerated, online);
    }
    CGLDestroyRendererInfo(info);
}

static void try_format(const char *name, int accelerated, int samples) {
    CGLPixelFormatAttribute attribs[32];
    int n = 0;
    if (accelerated) attribs[n++] = kCGLPFAAccelerated;
    attribs[n++] = kCGLPFAClosestPolicy;
    attribs[n++] = kCGLPFADoubleBuffer;
    attribs[n++] = kCGLPFAColorSize;
    attribs[n++] = (CGLPixelFormatAttribute)24;
    attribs[n++] = kCGLPFAAlphaSize;
    attribs[n++] = (CGLPixelFormatAttribute)8;
    attribs[n++] = kCGLPFADepthSize;
    attribs[n++] = (CGLPixelFormatAttribute)24;
    attribs[n++] = kCGLPFAStencilSize;
    attribs[n++] = (CGLPixelFormatAttribute)8;
    if (samples) {
        attribs[n++] = kCGLPFASampleBuffers;
        attribs[n++] = (CGLPixelFormatAttribute)1;
        attribs[n++] = kCGLPFASamples;
        attribs[n++] = (CGLPixelFormatAttribute)samples;
    }
    attribs[n] = (CGLPixelFormatAttribute)0;

    CGLPixelFormatObj pix = NULL;
    GLint npix = 0;
    CGLError err = CGLChoosePixelFormat(attribs, &pix, &npix);
    if (err != kCGLNoError || pix == NULL) {
        printf("%s: no pixel format (%s)\n", name, err != kCGLNoError ? CGLErrorString(err) : "none found");
        return;
    }
    CGLContextObj ctx = NULL;
    err = CGLCreateContext(pix, NULL, &ctx);
    if (err != kCGLNoError) {
        printf("%s: pixel format found, no context (%s)\n", name, CGLErrorString(err));
        CGLDestroyPixelFormat(pix);
        return;
    }
    CGLSetCurrentContext(ctx);
    printf("%s: OK, GL_RENDERER=%s, GL_VERSION=%s\n", name, (const char *)glGetString(GL_RENDERER),
           (const char *)glGetString(GL_VERSION));
    CGLSetCurrentContext(NULL);
    CGLDestroyContext(ctx);
    CGLDestroyPixelFormat(pix);
}

int main(void) {
    list_renderers();
    try_format("accelerated, 4 samples (GLFW and libqb today)", 1, 4);
    try_format("accelerated, no samples", 1, 0);
    try_format("any renderer, 4 samples", 0, 4);
    try_format("any renderer, no samples", 0, 0);
    return 0;
}
