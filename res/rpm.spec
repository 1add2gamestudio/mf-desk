Name:       manfendesk
Version:    1.5.3
Release:    0
Summary:    RPM package
License:    GPL-3.0
URL:        https://desk.1add2.com
Vendor:     1add2 APP Studio
Requires:   gtk3 libxcb libXfixes alsa-lib libva2 gstreamer1-plugins-base
Recommends: libayatana-appindicator-gtk3 libxdo

# https://docs.fedoraproject.org/en-US/packaging-guidelines/Scriptlets/

%description
The best open-source remote desktop client software, written in Rust.

%prep
# we have no source, so nothing here

%build
# we have no source, so nothing here

%global __python %{__python3}

%install
mkdir -p %{buildroot}/usr/bin/
mkdir -p %{buildroot}/usr/share/manfendesk/
mkdir -p %{buildroot}/usr/share/manfendesk/files/
mkdir -p %{buildroot}/usr/share/icons/hicolor/256x256/apps/
mkdir -p %{buildroot}/usr/share/icons/hicolor/scalable/apps/
install -m 755 $HBB/target/release/rustdesk %{buildroot}/usr/bin/manfendesk
install $HBB/libsciter-gtk.so %{buildroot}/usr/share/manfendesk/libsciter-gtk.so
install $HBB/res/manfendesk.service %{buildroot}/usr/share/manfendesk/files/
install $HBB/res/128x128@2x.png %{buildroot}/usr/share/icons/hicolor/256x256/apps/manfendesk.png
install $HBB/res/scalable.svg %{buildroot}/usr/share/icons/hicolor/scalable/apps/manfendesk.svg
install $HBB/res/manfendesk.desktop %{buildroot}/usr/share/manfendesk/files/
install $HBB/res/manfendesk-link.desktop %{buildroot}/usr/share/manfendesk/files/

%files
/usr/bin/manfendesk
/usr/share/manfendesk/libsciter-gtk.so
/usr/share/manfendesk/files/manfendesk.service
/usr/share/icons/hicolor/256x256/apps/manfendesk.png
/usr/share/icons/hicolor/scalable/apps/manfendesk.svg
/usr/share/manfendesk/files/manfendesk.desktop
/usr/share/manfendesk/files/manfendesk-link.desktop
/usr/share/manfendesk/files/__pycache__/*

%changelog
# let's skip this for now

%pre
# can do something for centos7
case "$1" in
  1)
    # for install
  ;;
  2)
    # for upgrade
    systemctl stop manfendesk || true
  ;;
esac

%post
cp /usr/share/manfendesk/files/manfendesk.service /etc/systemd/system/manfendesk.service
cp /usr/share/manfendesk/files/manfendesk.desktop /usr/share/applications/
cp /usr/share/manfendesk/files/manfendesk-link.desktop /usr/share/applications/
systemctl daemon-reload
systemctl enable manfendesk
systemctl start manfendesk
update-desktop-database

%preun
case "$1" in
  0)
    # for uninstall
    systemctl stop manfendesk || true
    systemctl disable manfendesk || true
    rm /etc/systemd/system/manfendesk.service || true
  ;;
  1)
    # for upgrade
  ;;
esac

%postun
case "$1" in
  0)
    # for uninstall
    rm /usr/share/applications/manfendesk.desktop || true
    rm /usr/share/applications/manfendesk-link.desktop || true
    update-desktop-database
  ;;
  1)
    # for upgrade
  ;;
esac
