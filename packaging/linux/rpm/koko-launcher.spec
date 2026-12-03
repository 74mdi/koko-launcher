# Built from prebuilt release binaries, so there is no compile step.
# rpmbuild -bb --define "kokogui /path/koko-launcher" --define "kokocli /path/koko" --define "kokover 0.1.0" --define "kokodir /path/packaging/linux" koko-launcher.spec
Name:           koko-launcher
Version:        %{kokover}
Release:        1
Summary:        Minimal Minecraft launcher
License:        MIT
URL:            https://github.com/74mdi/koko-launcher
Vendor:         7amdi
Packager:       7amdi <https://7amdi.is-a.dev>
ExclusiveArch:  x86_64 aarch64
Requires:       libxkbcommon
Recommends:     libwayland-client
Recommends:     libX11
Recommends:     vulkan-loader
AutoReqProv:    no
%global debug_package %{nil}
%global __strip /bin/true

%description
Koko Launcher by 7amdi, inspired by Prism Launcher. Instances, Fabric, Quilt,
Forge and NeoForge, Modrinth mods, Microsoft sign-in only.

%install
sh %{kokodir}/stage.sh %{kokogui} %{kokocli} %{buildroot} /usr %{version}

%files
/usr/bin/koko-launcher
/usr/bin/koko
/usr/share/applications/dev.koko.KokoLauncher.desktop
/usr/share/icons/hicolor/*/apps/dev.koko.KokoLauncher.png
/usr/share/metainfo/dev.koko.KokoLauncher.metainfo.xml
%license /usr/share/licenses/koko-launcher/LICENSE
%license /usr/share/licenses/koko-launcher/NOTICE.md
%license /usr/share/licenses/koko-launcher/THIRD-PARTY-NOTICES.md
/usr/lib/koko-launcher/
