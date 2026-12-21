#!/usr/bin/env bash
# Publish bigt installer files and release artifacts to the public S3 bucket.
#
# Layout under s3://$S3_BUCKET/$S3_PREFIX (default apps/bigt):
#   install.sh, install.ps1, uninstall.sh, uninstall.ps1
#   releases/<tag>/<artifacts>, SHA256SUMS, download-bases
#   releases/latest/version, releases/latest/download-bases (stable tags only)
#
# Public URLs use https://s3.bigt.ai/apps/bigt/... by default.
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
S3_ENDPOINT="${S3_ENDPOINT:-https://s3.bigt.ai}"
S3_BUCKET="${S3_BUCKET:-apps}"
S3_PREFIX="${S3_PREFIX:-bigt}"
S3_PREFIX="${S3_PREFIX#/}"
S3_PREFIX="${S3_PREFIX%/}"
PUBLIC_BASE="${PUBLIC_BASE:-${S3_ENDPOINT%/}/$S3_BUCKET/$S3_PREFIX}"

tag=""
artifacts_dir=""
update_latest=false
installers_only=false

usage() {
  cat <<'EOF'
Usage: scripts/publish_s3.sh [OPTIONS]

Options:
  --tag <tag>              Publish release artifacts for this release tag.
  --artifacts-dir <dir>    Directory containing release artifacts and optional SHA256SUMS.
  --update-latest          Also update releases/latest/version and download-bases.
  --installers-only        Upload only install.sh, install.ps1 and uninstall scripts.
  -h, --help               Show this help message.

Environment:
  S3_ENDPOINT    MinIO/S3 endpoint (default https://s3.bigt.ai)
  S3_BUCKET      Bucket name (default apps)
  S3_PREFIX      Key prefix inside the bucket (default bigt)
  S3_ACCESS_KEY  Access key (required)
  S3_SECRET_KEY  Secret key (required)
EOF
}

while [ "$#" -gt 0 ]; do
  case "$1" in
    --tag)
      [ "$#" -ge 2 ] || { echo "--tag requires a value" >&2; exit 2; }
      tag="$2"
      shift 2
      ;;
    --tag=*)
      tag="${1#--tag=}"
      shift
      ;;
    --artifacts-dir)
      [ "$#" -ge 2 ] || { echo "--artifacts-dir requires a value" >&2; exit 2; }
      artifacts_dir="$2"
      shift 2
      ;;
    --artifacts-dir=*)
      artifacts_dir="${1#--artifacts-dir=}"
      shift
      ;;
    --update-latest)
      update_latest=true
      shift
      ;;
    --installers-only)
      installers_only=true
      shift
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "Unknown option: $1" >&2
      usage >&2
      exit 2
      ;;
  esac
done

: "${S3_ACCESS_KEY:?set S3_ACCESS_KEY}"
: "${S3_SECRET_KEY:?set S3_SECRET_KEY}"

mode=""
MC_IMAGE="${MC_IMAGE:-ghcr.io/bigt-ai-platform/mc:latest}"
if command -v aws >/dev/null 2>&1; then
  mode="aws"
elif command -v mc >/dev/null 2>&1; then
  mode="mc"
elif command -v docker >/dev/null 2>&1; then
  mode="docker"
else
  echo "error: aws CLI, mc, or docker is required to publish to S3" >&2
  exit 1
fi

if [ "$mode" = "aws" ]; then
  export AWS_ACCESS_KEY_ID="$S3_ACCESS_KEY"
  export AWS_SECRET_ACCESS_KEY="$S3_SECRET_KEY"
  export AWS_DEFAULT_REGION="${AWS_DEFAULT_REGION:-us-east-1}"
  aws --endpoint-url "$S3_ENDPOINT" s3 ls "s3://$S3_BUCKET" >/dev/null
elif [ "$mode" = "mc" ]; then
  mc alias set bigt-publish "$S3_ENDPOINT" "$S3_ACCESS_KEY" "$S3_SECRET_KEY" >/dev/null
fi

upload() {
  local local_path="$1"
  local key="$2"
  local content_type="${3:-application/octet-stream}"
  key="${key#/}"
  key="$S3_PREFIX/$key"
  if [ "$mode" = "aws" ]; then
    aws --endpoint-url "$S3_ENDPOINT" s3 cp "$local_path" "s3://$S3_BUCKET/$key" \
      --content-type "$content_type" >/dev/null
  elif [ "$mode" = "mc" ]; then
    mc cp --attr "Content-Type=$content_type" "$local_path" "bigt-publish/$S3_BUCKET/$key" >/dev/null
  else
    docker run --rm \
      -e S3_ENDPOINT="$S3_ENDPOINT" \
      -e S3_ACCESS_KEY="$S3_ACCESS_KEY" \
      -e S3_SECRET_KEY="$S3_SECRET_KEY" \
      -e DEST="up/$S3_BUCKET/$key" \
      -e CONTENT_TYPE="$content_type" \
      -e LOCAL_FILE="/out/$(basename "$local_path")" \
      -v "$(dirname "$local_path"):/out:ro" \
      --entrypoint /bin/sh "$MC_IMAGE" -c \
      'mc alias set up "$S3_ENDPOINT" "$S3_ACCESS_KEY" "$S3_SECRET_KEY" >/dev/null && mc cp --attr "Content-Type=$CONTENT_TYPE" "$LOCAL_FILE" "$DEST" >/dev/null' \
      || { echo "error: docker mc upload failed for $local_path" >&2; exit 1; }
  fi
}

upload_text() {
  local text="$1"
  local key="$2"
  local content_type="${3:-text/plain; charset=utf-8}"
  local tmp
  tmp="$(mktemp)"
  printf '%s\n' "$text" > "$tmp"
  upload "$tmp" "$key" "$content_type"
  rm -f "$tmp"
}

publish_installers() {
  local scripts_dir="$repo_root/scripts"
  upload "$scripts_dir/install.sh" "install.sh" "text/x-shellscript"
  upload "$scripts_dir/install.ps1" "install.ps1" "text/plain; charset=utf-8"
  if [ -f "$scripts_dir/uninstall.sh" ]; then
    upload "$scripts_dir/uninstall.sh" "uninstall.sh" "text/x-shellscript"
  fi
  if [ -f "$scripts_dir/uninstall.ps1" ]; then
    upload "$scripts_dir/uninstall.ps1" "uninstall.ps1" "text/plain; charset=utf-8"
  fi
}

publish_installers

if [ "$installers_only" = true ]; then
  echo "Published install files to $PUBLIC_BASE/install.sh and $PUBLIC_BASE/install.ps1"
  exit 0
fi

[ -n "$tag" ] || { echo "error: --tag is required unless --installers-only is used" >&2; exit 2; }
[ -n "$artifacts_dir" ] || artifacts_dir="$repo_root/artifacts"
[ -d "$artifacts_dir" ] || { echo "error: artifacts directory not found: $artifacts_dir" >&2; exit 1; }

release_key="releases/$tag"
uploaded=0
while IFS= read -r -d '' asset; do
  name="$(basename "$asset")"
  case "$name" in
    SHA256SUMS|download-bases|release-provenance.json) continue ;;
  esac
  upload "$asset" "$release_key/$name" "application/octet-stream"
  uploaded=$((uploaded + 1))
done < <(find "$artifacts_dir" -type f \( -name '*.tar.gz' -o -name '*.exe' -o -name '*.zip' \) -print0)

if [ "$uploaded" -eq 0 ]; then
  echo "error: no release artifacts found in $artifacts_dir" >&2
  exit 1
fi

if [ -f "$artifacts_dir/SHA256SUMS" ]; then
  upload "$artifacts_dir/SHA256SUMS" "$release_key/SHA256SUMS" "text/plain; charset=utf-8"
else
  sums_file="$(mktemp)"
  (
    cd "$artifacts_dir"
    find . -maxdepth 2 -type f \( -name '*.tar.gz' -o -name '*.exe' -o -name '*.zip' \) -printf '%P\n' |
      sort | while IFS= read -r rel; do
        printf '%s  %s\n' "$(sha256sum "$rel" | awk '{print $1}')" "$(basename "$rel")"
      done
  ) > "$sums_file"
  upload "$sums_file" "$release_key/SHA256SUMS" "text/plain; charset=utf-8"
  rm -f "$sums_file"
fi

release_base="${PUBLIC_BASE%/}/$release_key"
upload_text "$release_base" "$release_key/download-bases"

if [ "$update_latest" = true ]; then
  upload_text "$tag" "releases/latest/version"
  upload_text "$release_base" "releases/latest/download-bases"
fi

echo "Published $uploaded release assets for $tag to $release_base"
