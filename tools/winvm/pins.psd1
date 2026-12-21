# What the suites VM gets that create.ps1 and game.ps1 both need, pinned by SHA-256 (tools\winvm\README.md, "The
# suites VM"). Read with Import-PowerShellDataFile.
#
# Node.js runs a game port's browser tests (tools\winvm\game.ps1). The VM has no Node: game.ps1 copies this zip onto
# the cache disk until a VM made by create.ps1 -Shape Suites has it installed. Checked 2026-11-17 against
# https://nodejs.org/dist/v24.22.3/SHASUMS256.txt (v24.22.3: LTS "Krypton", a security release of 2026-11-10).
#
# The Emscripten SDK of the wasm steps (OpenSpec change wasm-console, design D8) is not downloaded: it is installed by
# hand with emsdk in ..\emsdk (AGENTS.md, "Where things live"), and suites.ps1 -Emsdk copies that folder in. Its
# release must be this one, the driver's EMSDK_RELEASE (crates\driver\src\toolchain.rs).
#
# Mesa's software OpenGL (llvmpipe), from the Windows builds of pal1000/mesa-dist-win, MIT license: create.ps1 puts its
# two DLLs in the test VMs, and .github\workflows\merge.yml on GitHub's Windows runner (OpenSpec change merge-on-github,
# design D5). Neither display has an OpenGL that can make a QB64 program's window.
@{
    Emsdk = @{
        Version = '7.0.0'
    }
    Mesa = @{
        Version = '26.2.5'
        File    = 'mesa3d-26.2.5-release-msvc.7z'
        Url     = 'https://github.com/pal1000/mesa-dist-win/releases/download/26.2.5/mesa3d-26.2.5-release-msvc.7z'
        Sha256  = '997123ef4ce8896204ab912d5b54f19372c487ff9835bcefafa2fca23b8953c2'
        Dlls    = 'opengl32.dll', 'libgallium_wgl.dll'
    }
    Node = @{
        Version = '24.22.3'
        File    = 'node-v24.22.3-win-x64.zip'
        Url     = 'https://nodejs.org/dist/v24.22.3/node-v24.22.3-win-x64.zip'
        Sha256  = 'e612af99f626ab415ea225af6bce5c971feb448cb5cae250bb1c3fa50c5f7d9f'
    }
}
