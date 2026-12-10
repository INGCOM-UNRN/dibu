#!/usr/bin/env bash
# Renderiza todos los fixtures YAML/YML de `fixtures/` a SVG (o PDF con `--format pdf`).
#
# Uso:
#   scripts/render_fixtures.sh [--out DIR] [--color] [--theme PRESET|ARCHIVO] [--format svg|pdf] [--strict]
#
# Variables de entorno:
#   DIBU_BIN   Ruta al binario `dibu` (si no se indica, usa `./target/release/dibu`,
#              `./target/debug/dibu`, o compila con `cargo build --release -p dibu-cli`).

set -euo pipefail

RAIZ="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT_DIR="$RAIZ/fixtures/output"
EXTRA_ARGS=()

while [[ $# -gt 0 ]]; do
  case "$1" in
    --out|-o)
      OUT_DIR="$2"
      shift 2
      ;;
    --color|--strict)
      EXTRA_ARGS+=("$1")
      shift
      ;;
    --theme|--format)
      EXTRA_ARGS+=("$1" "$2")
      shift 2
      ;;
    -h|--help)
      sed -n '2,10p' "$0" | sed 's/^# \{0,1\}//'
      exit 0
      ;;
    *)
      echo "Opción desconocida: $1" >&2
      exit 2
      ;;
  esac
done

if [[ -z "${DIBU_BIN:-}" ]]; then
  if [[ -x "$RAIZ/target/release/dibu" ]]; then
    DIBU_BIN="$RAIZ/target/release/dibu"
  elif [[ -x "$RAIZ/target/debug/dibu" ]]; then
    DIBU_BIN="$RAIZ/target/debug/dibu"
  else
    echo "Compilando dibu (release)..." >&2
    cargo build --release -p dibu-cli --manifest-path "$RAIZ/Cargo.toml"
    DIBU_BIN="$RAIZ/target/release/dibu"
  fi
fi

mkdir -p "$OUT_DIR"

mapfile -t FIXTURES < <(
  find "$RAIZ/fixtures" \
    -path "$RAIZ/fixtures/output" -prune -o \
    -type f \( -name '*.yaml' -o -name '*.yml' \) -print | sort
)

if [[ ${#FIXTURES[@]} -eq 0 ]]; then
  echo "No se encontraron fixtures YAML en $RAIZ/fixtures" >&2
  exit 1
fi

fallos=0
total_archivos=0
for f in "${FIXTURES[@]}"; do
  rel="${f#"$RAIZ/fixtures/"}"
  sub="${rel%.*}"
  destino="$OUT_DIR/$sub"
  mkdir -p "$destino"
  echo "==> $rel -> ${destino#"$RAIZ/"}"
  if ! "$DIBU_BIN" render "$f" -o "$destino" "${EXTRA_ARGS[@]}"; then
    echo "✗ Falló $rel" >&2
    fallos=$((fallos + 1))
  fi
  total_archivos=$((total_archivos + 1))
done

generados=$(find "$OUT_DIR" -type f \( -name '*.svg' -o -name '*.pdf' \) | wc -l)
echo ""
echo "Resumen: $total_archivos fixtures procesados, $generados artefactos en $OUT_DIR (fallos: $fallos)"

if [[ $fallos -gt 0 ]]; then
  exit 1
fi
