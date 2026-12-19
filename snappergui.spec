%global upstream_version 2.0.0-beta.1
Name:           snappergui
Version:        2.0.0~beta.1
Release:        0
Summary:        Graphical frontend for Snapper
License:        GPL-3.0-or-later
URL:            https://linuxdesktoptools.rf.gd
Source0:        %{name}-%{upstream_version}.tar.gz
Source1:        vendor.tar.gz
BuildRequires:  cargo
BuildRequires:  rust
BuildRequires:  gcc
BuildRequires:  pkgconfig
BuildRequires:  pkgconfig(fontconfig)
BuildRequires:  pkgconfig(xkbcommon)
BuildRequires:  pkgconfig(wayland-client)
BuildRequires:  desktop-file-utils
BuildRequires:  polkit
%if 0%{?fedora}
BuildRequires:  libappstream-glib
%else
BuildRequires:  appstream-glib
%endif
BuildRequires:  hicolor-icon-theme
Requires:       snapper
Requires:       polkit
%if 0%{?fedora}
Requires:       libxkbcommon%{?_isa}
%else
Requires:       libxkbcommon0
%endif

%description
SnapperGUI displays Snapper configurations and filesystem snapshots and
supports creating and removing snapshots using a graphical interface.

%prep
%setup -q -n %{name}-%{upstream_version} -a 1
mkdir -p .cargo
cat > .cargo/config.toml <<'CARGO'
[source.crates-io]
replace-with = "vendored-sources"
[source.vendored-sources]
directory = "vendor"
CARGO

%build
cargo build --release --locked --offline

%check
cargo test --locked --offline --lib

%install
install -Dpm0755 target/release/snappergui %{buildroot}%{_bindir}/snappergui
install -Dpm0755 target/release/snappergui-helper %{buildroot}%{_libexecdir}/snappergui-helper
install -Dpm0644 packaging/no.bjarte.snappergui.policy %{buildroot}%{_datadir}/polkit-1/actions/no.bjarte.snappergui.policy
install -Dpm0644 snappergui.desktop %{buildroot}%{_datadir}/applications/snappergui.desktop
install -Dpm0644 snappergui.metainfo.xml %{buildroot}%{_datadir}/metainfo/snappergui.metainfo.xml
install -Dpm0644 snappergui.svg %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/snappergui.svg
desktop-file-validate %{buildroot}%{_datadir}/applications/snappergui.desktop
appstream-util validate-relax --nonet %{buildroot}%{_datadir}/metainfo/snappergui.metainfo.xml

%files
%license LICENSE
%doc README.md
%{_bindir}/snappergui
%{_libexecdir}/snappergui-helper
%{_datadir}/polkit-1/actions/no.bjarte.snappergui.policy
%{_datadir}/applications/snappergui.desktop
%{_datadir}/metainfo/snappergui.metainfo.xml
%{_datadir}/icons/hicolor/scalable/apps/snappergui.svg

%changelog
* Sat Dec 19 2026 Bjarte <bjarte.kaldestad@gmail.com>
- First beta release; retain existing snappergui package and application ID.
- Support Fedora and openSUSE dependency naming in a shared spec.
- Use standard Slint configuration; fix Wayland input.
- Improve snapshot table and busy indicator.
- Remember theme and window dimensions.
