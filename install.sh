#!/usr/bin/env bash
#
# MieruWebUI installer
#
# Local:
#   chmod +x install.sh && ./install.sh
#
# Remote (set REPO_URL to your git repository):
#   curl -fsSL https://raw.githubusercontent.com/USER/MieruWebUI/main/install.sh | bash
#
# Environment variables:
#   INSTALL_DIR      — install path (default: /opt/mieruwebui)
#   REPO_URL         — git clone URL if sources are not present
#   REPO_BRANCH      — git branch (default: main)
#   ADMIN_USERNAME   — admin login (default: admin)
#   ADMIN_PASSWORD   — admin password (auto-generated if unset)
#   BIND_ADDR        — listen address (default: 0.0.0.0:8080)
#   PUBLIC_BASE_URL  — public URL for subscription QR (default: http://SERVER_IP:8080)
#   SKIP_SYSTEMD     — set to 1 to skip systemd unit creation
#   SKIP_BUILD       — set to 1 to skip cargo/npm build (dev only)
#
if [ -z "${BASH_VERSION:-}" ]; then
  exec bash "$0" "$@"
fi

set -euo pipefail

INSTALL_DIR="${INSTALL_DIR:-/opt/mieruwebui}"
REPO_URL="${REPO_URL:-}"
REPO_BRANCH="${REPO_BRANCH:-main}"
ADMIN_USERNAME="${ADMIN_USERNAME:-admin}"
BIND_ADDR="${BIND_ADDR:-0.0.0.0:8080}"
MITA_BIN_PATH="${MITA_BIN_PATH:-mita}"
SERVICE_USER="${SERVICE_USER:-mieruwebui}"
SERVICE_NAME="${SERVICE_NAME:-mieruwebui}"

log()  { printf '\033[1;32m[install]\033[0m %s\n' "$*"; }
warn() { printf '\033[1;33m[install]\033[0m %s\n' "$*"; }
err()  { printf '\033[1;31m[install]\033[0m %s\n' "$*" >&2; }

need_root() {
  if [[ "${EUID:-$(id -u)}" -ne 0 ]]; then
    err "Run as root: sudo bash install.sh"
    exit 1
  fi
}

rand_secret() {
  if command -v openssl >/dev/null 2>&1; then
    openssl rand -hex 32
  else
    tr -dc 'A-Za-z0-9' </dev/urandom | head -c 48
    echo
  fi
}

detect_server_ip() {
  hostname -I 2>/dev/null | awk '{print $1}' || echo "127.0.0.1"
}

resolve_source_dir() {
  # Running as ./install.sh from repository
  if [[ -n "${BASH_SOURCE[0]:-}" && "${BASH_SOURCE[0]}" != "bash" && -f "$(dirname "${BASH_SOURCE[0]}")/backend/Cargo.toml" ]]; then
    cd "$(dirname "${BASH_SOURCE[0]}")"
    pwd
    return
  fi

  # Already inside project
  if [[ -f "./backend/Cargo.toml" && -f "./frontend/package.json" ]]; then
    pwd
    return
  fi

  # Clone repository
  if [[ -z "${REPO_URL}" ]]; then
    err "Sources not found. Set REPO_URL to clone the repository, e.g.:"
    err "  REPO_URL=https://github.com/you/MieruWebUI.git bash install.sh"
    exit 1
  fi

  log "Cloning ${REPO_URL} (branch: ${REPO_BRANCH})..."
  rm -rf "${INSTALL_DIR}"
  mkdir -p "$(dirname "${INSTALL_DIR}")"
  git clone --depth 1 --branch "${REPO_BRANCH}" "${REPO_URL}" "${INSTALL_DIR}"
  echo "${INSTALL_DIR}"
}

install_system_packages() {
  log "Installing system dependencies..."

  if command -v apt-get >/dev/null 2>&1; then
    export DEBIAN_FRONTEND=noninteractive
    apt-get update -qq
    apt-get install -y -qq \
      ca-certificates curl git build-essential pkg-config libssl-dev \
      nodejs npm
  elif command -v dnf >/dev/null 2>&1; then
    dnf install -y curl git gcc gcc-c++ make openssl-devel nodejs npm
  elif command -v yum >/dev/null 2>&1; then
    yum install -y curl git gcc gcc-c++ make openssl-devel nodejs npm
  else
    warn "Unknown package manager. Ensure installed: git, curl, gcc, openssl, nodejs, npm"
  fi
}

install_rust() {
  if command -v cargo >/dev/null 2>&1; then
    log "Rust already installed: $(rustc --version)"
    return
  fi

  log "Installing Rust via rustup..."
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
  # shellcheck disable=SC1091
  source "${HOME}/.cargo/env"
}

create_service_user() {
  if id "${SERVICE_USER}" &>/dev/null; then
    log "User ${SERVICE_USER} already exists"
  else
    log "Creating system user ${SERVICE_USER}..."
    useradd --system --home "${INSTALL_DIR}" --shell /usr/sbin/nologin "${SERVICE_USER}"
  fi

  if getent group mita >/dev/null 2>&1; then
    log "Adding ${SERVICE_USER} to group mita..."
    usermod -aG mita "${SERVICE_USER}" || warn "Could not add user to mita group"
  else
    warn "Group 'mita' not found — install mita first or run service as root"
  fi
}

write_env_file() {
  local env_file="${INSTALL_DIR}/.env"
  local jwt_secret subscription_token admin_password public_url

  jwt_secret="$(rand_secret)"
  subscription_token="$(rand_secret)"
  admin_password="${ADMIN_PASSWORD:-$(rand_secret | head -c 16)}"

  if [[ -z "${PUBLIC_BASE_URL:-}" ]]; then
    local ip
    ip="$(detect_server_ip)"
    local port="${BIND_ADDR##*:}"
    public_url="http://${ip}:${port}"
  else
    public_url="${PUBLIC_BASE_URL}"
  fi

  log "Writing ${env_file}..."
  cat >"${env_file}" <<EOF
DATABASE_URL=sqlite:./data/mieru.db?mode=rwc
BIND_ADDR=${BIND_ADDR}
JWT_SECRET=${jwt_secret}
JWT_EXPIRY_HOURS=24
ADMIN_USERNAME=${ADMIN_USERNAME}
ADMIN_PASSWORD=${admin_password}
SUBSCRIPTION_TOKEN=${subscription_token}
PUBLIC_BASE_URL=${public_url}
MITA_BIN_PATH=${MITA_BIN_PATH}
CORS_ORIGIN=${public_url}
RUST_LOG=info
EOF

  chmod 600 "${env_file}"

  cat >"${INSTALL_DIR}/credentials.txt" <<EOF
MieruWebUI credentials (keep secret!)
=====================================
URL:      ${public_url}
Username: ${ADMIN_USERNAME}
Password: ${admin_password}

Swagger:  ${public_url}/swagger
EOF
  chmod 600 "${INSTALL_DIR}/credentials.txt"

  log "Admin credentials saved to ${INSTALL_DIR}/credentials.txt"
}

build_project() {
  if [[ "${SKIP_BUILD:-0}" == "1" ]]; then
    warn "SKIP_BUILD=1 — skipping build"
    return
  fi

  log "Building frontend..."
  cd "${INSTALL_DIR}/frontend"
  npm ci --no-audit --no-fund 2>/dev/null || npm install --no-audit --no-fund
  npm run build

  log "Building backend (release)..."
  cd "${INSTALL_DIR}/backend"
  # Load rust for non-root installs that used rustup
  if [[ -f "${HOME}/.cargo/env" ]]; then
    # shellcheck disable=SC1091
    source "${HOME}/.cargo/env"
  fi
  cargo build --release

  mkdir -p "${INSTALL_DIR}/backend/data"
}

install_systemd_unit() {
  if [[ "${SKIP_SYSTEMD:-0}" == "1" ]]; then
    warn "SKIP_SYSTEMD=1 — skipping systemd unit"
    return
  fi

  log "Installing systemd service ${SERVICE_NAME}..."
  cat >/etc/systemd/system/${SERVICE_NAME}.service <<EOF
[Unit]
Description=MieruWebUI — mieru proxy admin panel
After=network.target mita.service
Wants=network.target

[Service]
Type=simple
User=${SERVICE_USER}
Group=${SERVICE_USER}
WorkingDirectory=${INSTALL_DIR}/backend
EnvironmentFile=${INSTALL_DIR}/.env
ExecStart=${INSTALL_DIR}/backend/target/release/mieru-webui
Restart=on-failure
RestartSec=5

# mita CLI access
AmbientCapabilities=
NoNewPrivileges=true

[Install]
WantedBy=multi-user.target
EOF

  systemctl daemon-reload
  systemctl enable "${SERVICE_NAME}"
  systemctl restart "${SERVICE_NAME}"

  log "Service started: systemctl status ${SERVICE_NAME}"
}

set_permissions() {
  log "Setting permissions..."
  chown -R "${SERVICE_USER}:${SERVICE_USER}" "${INSTALL_DIR}"
  chmod +x "${INSTALL_DIR}/backend/target/release/mieru-webui"
}

copy_to_install_dir() {
  local source_dir="$1"

  if [[ "$(realpath "${source_dir}")" == "$(realpath "${INSTALL_DIR}")" ]]; then
    log "Installing in place: ${INSTALL_DIR}"
    return
  fi

  log "Copying sources to ${INSTALL_DIR}..."
  mkdir -p "${INSTALL_DIR}"
  rsync -a --exclude backend/target --exclude frontend/node_modules --exclude .git \
    "${source_dir}/" "${INSTALL_DIR}/"
}

main() {
  need_root

  log "MieruWebUI installer"
  log "Install directory: ${INSTALL_DIR}"

  install_system_packages
  install_rust

  local source_dir
  source_dir="$(resolve_source_dir)"
  copy_to_install_dir "${source_dir}"

  create_service_user

  if [[ ! -f "${INSTALL_DIR}/.env" ]]; then
    write_env_file
  else
    warn ".env already exists — keeping current configuration"
  fi

  build_project
  set_permissions
  install_systemd_unit

  log "Installation complete!"
  log "Panel URL: $(grep '^PUBLIC_BASE_URL=' "${INSTALL_DIR}/.env" | cut -d= -f2-)"
  if [[ -f "${INSTALL_DIR}/credentials.txt" ]]; then
    log "Login details: ${INSTALL_DIR}/credentials.txt"
  fi
  log "Commands:"
  log "  systemctl status ${SERVICE_NAME}"
  log "  journalctl -u ${SERVICE_NAME} -f"
}

main "$@"
