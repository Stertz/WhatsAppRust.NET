#!/usr/bin/env bash
# Writes proto/whatsapp.proto from the source of whatsapp-rust. Usage: sync-proto.sh <source>
set -euo pipefail
sed 's/\r$//; s/^package whatsapp;$/package whatsapp;\n\noption csharp_namespace = "WhatsAppRust.NET.Protocol";/' \
  "$1/waproto/src/whatsapp.proto" > "$(dirname "$0")/../proto/whatsapp.proto"
