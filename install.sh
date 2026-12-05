#!/bin/bash
set -euo pipefail

# Agent Inspector Installer
# Usage: curl -fsSL https://raw.githubusercontent.com/yourusername/agent-inspector/main/install.sh | bash

BINARY_NAME="agent-inspector"
REPO="yourusername/agent-inspector"
INSTALL_DIR="${HOME}/.local/bin"

# Detect OS and architecture
OS="$(uname -s | tr '[:upper:]' '[:lower:]')"
ARCH="$(uname -m)"

case "${ARCH}" in
    x86_64) ARCH="x86_64" ;;
    aarch64|arm64) ARCH="aarch64" ;;
    *)
        echo "Error: Unsupported architecture: ${ARCH}"
        exit 1
        ;;
esac

case "${OS}" in
    linux|darwin)
        # OK
        ;;
    *)
        echo "Error: Unsupported OS: ${OS}"
        exit 1
        ;;
esac

# Get latest release version
LATEST_VERSION=$(curl -fsSL "https://api.github.com/repos/${REPO}/releases/latest" | grep '"tag_name":' | sed -E 's/.*"([^"]+)".*/\1/')

if [ -z "${LATEST_VERSION}" ]; then
    echo "Error: Could not determine latest version"
    exit 1
fi

echo "Installing Agent Inspector ${LATEST_VERSION}..."

# Download binary
BINARY_URL="https://github.com/${REPO}/releases/download/${LATEST_VERSION}/${BINARY_NAME}-${OS}-${ARCH}"
TMP_FILE=$(mktemp)

echo "Downloading from: ${BINARY_URL}"
curl -fsSL "${BINARY_URL}" -o "${TMP_FILE}"

# Create install directory if it doesn't exist
mkdir -p "${INSTALL_DIR}"

# Install binary
chmod +x "${TMP_FILE}"
mv "${TMP_FILE}" "${INSTALL_DIR}/${BINARY_NAME}"

echo "✓ Installed ${BINARY_NAME} to ${INSTALL_DIR}/${BINARY_NAME}"

# Check if INSTALL_DIR is in PATH
if [[ ":$PATH:" != *":${INSTALL_DIR}:"* ]]; then
    echo ""
    echo "⚠ Warning: ${INSTALL_DIR} is not in your PATH"
    echo "Add this to your shell configuration (~/.bashrc, ~/.zshrc, etc.):"
    echo "  export PATH=\"\$HOME/.local/bin:\$PATH\""
fi

echo ""
echo "Installation complete! Run '${BINARY_NAME} --help' to get started."