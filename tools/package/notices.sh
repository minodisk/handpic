#!/usr/bin/env bash

set -o errexit
set -o pipefail
set -o nounset

# notices.sh — copies the license notices every package of the app
# ships into the given folder, so each platform carries the same set.
#
# Usage: notices.sh <licenses-dir>

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
dest="${1:?usage: notices.sh <licenses-dir>}"

# Each notice's source in the repository and its name in the folder.
notices=(
	"crates/app/packaging/NOTICE-gpui:NOTICE-gpui"
	"crates/app/LICENSE-lucide:LICENSE-lucide"
	"crates/app/themes/LICENSE:LICENSE-themes"
	"crates/core/models/LICENSE:LICENSE-yunet"
	"crates/core/models/LICENSE-mediapipe:LICENSE-mediapipe"
	"crates/core/LICENSE-pillow:LICENSE-pillow"
	"crates/core/LICENSE-focuspoints:LICENSE-focuspoints"
	"LICENSE-MIT:LICENSE-MIT"
	"LICENSE-APACHE:LICENSE-APACHE"
)

mkdir -p "${dest}"
for notice in "${notices[@]}"; do
	cp "${root}/${notice%%:*}" "${dest}/${notice#*:}"
done
