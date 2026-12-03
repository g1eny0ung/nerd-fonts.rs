#!/usr/bin/env bash
set -euo pipefail

VERSION="${1:-v3.5.1}"

echo "Getting glyphnames.json (${VERSION}) ..."

curl -fsSL "https://raw.githubusercontent.com/ryanoasis/nerd-fonts/${VERSION}/glyphnames.json" -o resources/glyphnames.json

echo "Downloaded."

cargo run

mv resources/nerd-fonts-generated.yaml ../../resources/nerd-fonts-generated.yaml
