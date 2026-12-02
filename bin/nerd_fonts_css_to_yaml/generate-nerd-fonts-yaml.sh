#!/usr/bin/env bash
set -euo pipefail

VERSION="${1:-v3.5.1}"

echo "Getting nerd-fonts-generated.css (${VERSION}) ..."

curl -fsSL "https://raw.githubusercontent.com/ryanoasis/nerd-fonts/${VERSION}/css/nerd-fonts-generated.css" -o resources/nerd-fonts-generated.css

echo "Downloaded."

cargo run

mv resources/nerd-fonts-generated.yaml ../../resources/nerd-fonts-generated.yaml
