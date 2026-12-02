"""Package actual native Cargo outputs. Run on the target OS; no runtime Python needed."""
import argparse
from pathlib import Path
import plistlib
import shutil
import subprocess
import tarfile
import tempfile
import tomllib
import zipfile

ROOT = Path(__file__).resolve().parent.parent
VERSION = tomllib.loads((ROOT / 'Cargo.toml').read_text())['package']['version']
ASSETS = {
    'x86_64-pc-windows-msvc': 'windows-x64', 'aarch64-pc-windows-msvc': 'windows-arm64',
    'x86_64-apple-darwin': 'macos-x64', 'aarch64-apple-darwin': 'macos-arm64',
    'x86_64-unknown-linux-gnu': 'linux-x64', 'aarch64-unknown-linux-gnu': 'linux-arm64',
}


def run(*args):
    subprocess.run([str(arg) for arg in args], check=True)


def copy_binary(source, dest):
    shutil.copy2(source, dest)
    dest.chmod(0o755)


def portable_zip(stage, dest):
    with zipfile.ZipFile(dest, 'w', zipfile.ZIP_DEFLATED) as archive:
        for path in sorted(stage.rglob('*')):
            if path.is_file():
                archive.write(path, path.relative_to(stage.parent))


def mac_package(stage, gui, cli, dest, asset):
    app = stage / 'LocalAI Doctor.app'
    contents = app / 'Contents'
    macos = contents / 'MacOS'
    resources = contents / 'Resources'
    macos.mkdir(parents=True)
    resources.mkdir()
    copy_binary(gui, macos / 'localai-doctor-gui')
    shutil.copy2(ROOT / 'packaging/localai-doctor.icns', resources)
    shutil.copy2(ROOT / 'LICENSE', resources)
    (contents / 'Info.plist').write_bytes(plistlib.dumps({
        'CFBundleExecutable': 'localai-doctor-gui',
        'CFBundleIdentifier': 'org.localaidoctor.desktop',
        'CFBundleName': 'LocalAI Doctor', 'CFBundleDisplayName': 'LocalAI Doctor',
        'CFBundlePackageType': 'APPL', 'CFBundleIconFile': 'localai-doctor.icns',
        'CFBundleShortVersionString': VERSION, 'CFBundleVersion': VERSION,
        'NSHighResolutionCapable': True,
    }))
    run('codesign', '--force', '--sign', '-', app)
    run('codesign', '--verify', '--strict', app)
    copy_binary(cli, stage / 'localai-doctor')
    portable_zip(stage, dest / f'localai-doctor-{asset}-portable.zip')
    with tempfile.TemporaryDirectory() as tmp:
        volume = Path(tmp) / 'volume'
        volume.mkdir()
        run('ditto', app, volume / app.name)
        (volume / 'Applications').symlink_to('/Applications', target_is_directory=True)
        run('hdiutil', 'create', '-ov', '-volname', 'LocalAI Doctor', '-srcfolder', volume,
            '-format', 'UDZO', dest / f'localai-doctor-{asset}.dmg')
        run('hdiutil', 'verify', dest / f'localai-doctor-{asset}.dmg')


def linux_package(stage, gui, cli, dest, asset):
    copy_binary(gui, stage / 'localai-doctor-gui')
    copy_binary(cli, stage / 'localai-doctor')
    with tarfile.open(dest / f'localai-doctor-{asset}-portable.tar.gz', 'w:gz') as archive:
        archive.add(stage, arcname=stage.name)
    with tempfile.TemporaryDirectory() as tmp:
        pkg = Path(tmp) / 'package'
        for folder in ('DEBIAN', 'usr/bin', 'usr/share/applications',
                       'usr/share/icons/hicolor/scalable/apps', 'usr/share/doc/localai-doctor'):
            (pkg / folder).mkdir(parents=True)
        for binary in (gui, cli):
            copy_binary(binary, pkg / 'usr/bin' / binary.name)
        shutil.copy2(ROOT / 'packaging/localai-doctor.desktop', pkg / 'usr/share/applications')
        shutil.copy2(ROOT / 'packaging/localai-doctor.svg', pkg / 'usr/share/icons/hicolor/scalable/apps')
        shutil.copy2(ROOT / 'LICENSE', pkg / 'usr/share/doc/localai-doctor/copyright')
        arch = 'arm64' if asset.endswith('arm64') else 'amd64'
        # Baseline matches Ubuntu 24.04 runners; runtime libraries include dlopen dependencies.
        (pkg / 'DEBIAN/control').write_text(
            f'Package: localai-doctor\nVersion: {VERSION}\nArchitecture: {arch}\n'
            'Maintainer: LocalAI Doctor Contributors\nSection: utils\nPriority: optional\n'
            'Depends: libc6 (>= 2.39), libgcc-s1, libgl1, libegl1, libx11-6, libxi6, '
            'libxcursor1, libxrandr2, libxkbcommon0, libwayland-client0, libwayland-cursor0, '
            'libwayland-egl1, libxkbcommon-x11-0, libxcb1\n'
            'Recommends: pciutils, libgl1-mesa-dri\n'
            'Description: Local AI hardware inspector and benchmark\n'
            ' Inspect hardware, estimate model memory fit and benchmark local inference servers.\n')
        result = dest / f'localai-doctor-{asset}.deb'
        run('dpkg-deb', '--root-owner-group', '--build', pkg, result)
        run('dpkg-deb', '--info', result)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('target', choices=ASSETS)
    parser.add_argument('--bin-dir', type=Path, help='Override native Cargo output directory')
    parser.add_argument('--dist', type=Path, default=ROOT / 'dist')
    args = parser.parse_args()
    asset = ASSETS[args.target]
    source = args.bin_dir or ROOT / 'target' / args.target / 'release'
    suffix = '.exe' if asset.startswith('windows') else ''
    cli, gui = (source / (name + suffix) for name in ('localai-doctor', 'localai-doctor-gui'))
    for path in (cli, gui):
        if not path.is_file() or path.stat().st_size == 0:
            raise SystemExit(f'Missing build output: {path}. Build both native binaries first.')
    dest = args.dist.resolve()
    dest.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as tmp:
        stage = Path(tmp) / 'LocalAI-Doctor'
        stage.mkdir()
        for name in ('LICENSE', 'README.md'):
            shutil.copy2(ROOT / name, stage)
        shutil.copy2(ROOT / 'docs/INSTALL.md', stage / 'INSTALL.md')
        if asset.startswith('windows'):
            copy_binary(gui, stage / gui.name)
            copy_binary(cli, stage / cli.name)
            portable_zip(stage, dest / f'localai-doctor-{asset}-portable.zip')
        elif asset.startswith('macos'):
            mac_package(stage, gui, cli, dest, asset)
        else:
            linux_package(stage, gui, cli, dest, asset)


if __name__ == '__main__':
    main()
