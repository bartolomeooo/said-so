#!/bin/sh
set -eu
as_root=
[ "$(id -u)" -eq 0 ] || as_root=sudo
export DEBIAN_FRONTEND=noninteractive
$as_root apt-get update
$as_root apt-get install -y --no-install-recommends build-essential ca-certificates cmake curl \
  libasound2-dev libclang-dev libdbus-1-dev libgtk-3-dev libvulkan-dev libwebkit2gtk-4.1-dev pkg-config xz-utils
