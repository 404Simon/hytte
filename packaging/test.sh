#!/bin/bash
set -euo pipefail

older=$1 newer=$2 version=$3
export HOME=/root XDG_RUNTIME_DIR=/tmp

serve() {
    rm -rf /repo
    mkdir /repo
    cp -R "$1/." /repo
    sed -i 's|https://404simon.github.io/hytte|file:///repo|' /repo/hytte.{sources,repo}
}

if command -v apt-get > /dev/null; then
    export DEBIAN_FRONTEND=noninteractive
    refresh() { apt-get update; }
    install() { apt-get install -y "$@"; }
    upgrade() { apt-get upgrade -y; }
    remove() { apt-get purge -y hytte; }
    package_version() { dpkg-query -W -f '${Version}' hytte; }
    add_repo() {
        cp /repo/hytte-archive-keyring.gpg /usr/share/keyrings/
        cp /repo/hytte.sources /etc/apt/sources.list.d/
    }
    extras=(xvfb xauth)
else
    refresh() { dnf makecache -y --refresh; }
    install() { dnf install -y "$@"; }
    upgrade() { dnf upgrade -y hytte; }
    remove() { dnf remove -y hytte; }
    package_version() { rpm -q --qf '%{VERSION}-%{RELEASE}' hytte; }
    add_repo() { cp /repo/hytte.repo /etc/yum.repos.d/; }
    extras=(xorg-x11-server-Xvfb xorg-x11-xauth)
fi

serve "$older"
add_repo
refresh
install hytte
test "$(package_version)" = 0.0.1-1

serve "$newer"
refresh
upgrade
test "$(package_version)" = "$version-1"
hytte --version

install "${extras[@]}"
status=0
timeout 10 xvfb-run -a -s '-screen 0 1280x1024x24 -noreset' hytte-desktop || status=$?
test "$status" = 124
[[ $(hytte next 2>&1 || true) == *"nobody is logged in"* ]]

remove
test ! -e /usr/bin/hytte
test ! -e /usr/lib/systemd/user/hytte.service
