#!/usr/bin/env bash
# Publish a new version of Burden Over to GitHub Releases. Installed copies notice it
# the next time they open and show «Nueva versión X» in the top bar.
#
#   ./release.sh 1.2.0 "Arreglé X" "Añadí Y"      (each note is one point of «Novedades»)
set -euo pipefail
cd "$(dirname "$0")"

VER="${1:?uso: ./release.sh <versión, p. ej. 1.2.0> \"novedad\" [\"otra novedad\" …]}"
shift
[[ "$VER" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "La versión debe ser como 1.2.0"; exit 1; }
[ $# -gt 0 ] || { echo "Escribe al menos una novedad: ./release.sh $VER \"Qué cambió\""; exit 1; }
[ -z "$(git status --porcelain)" ] || { echo "Primero haz commit de tus cambios."; exit 1; }
if git rev-parse -q --verify "refs/tags/v$VER" >/dev/null || gh release view "v$VER" >/dev/null 2>&1; then
  echo "v$VER ya existe."; exit 1
fi
CUR=$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)
if [ "$CUR" = "$VER" ] || [ "$(printf '%s\n%s\n' "$CUR" "$VER" | sort -V | tail -1)" != "$VER" ]; then
  echo "v$VER no es mayor que la actual ($CUR): las apps instaladas no la verían."; exit 1
fi

sed -i "0,/^version = \".*\"/s//version = \"$VER\"/" Cargo.toml
rm -f dist/BurdenOver-Windows.exe dist/BurdenOver-Linux.zip dist/burden-over-linux
./package.sh
for f in BurdenOver-Windows.exe BurdenOver-Linux.zip burden-over-linux; do
  if [ ! -f "dist/$f" ]; then
    echo "Falta dist/$f: no publico nada."; git checkout Cargo.toml Cargo.lock; exit 1
  fi
done

NOTES="## Burden Over $VER

### Nuevo"
for n in "$@"; do NOTES+=$'\n'"- $n"; done
NOTES+="

### Descargas
| Sistema | Archivo |
|---|---|
| 🪟 Windows | \`BurdenOver-Windows.exe\`: ábrelo y se instala solo (si Windows avisa: *Más información → Ejecutar de todas formas*). |
| 🐧 Linux | \`BurdenOver-Linux.zip\`: descomprímelo y abre \`BurdenOver\`. |

¿Ya la tienes instalada? No descargues nada: abre la app y pulsa **Nueva versión $VER** arriba.
\`burden-over-linux\` es el archivo que usa el actualizador en Linux."

git add Cargo.toml Cargo.lock
git commit -qm "Release $VER"
git tag "v$VER"
git push -q origin HEAD "v$VER"
gh release create "v$VER" dist/BurdenOver-Windows.exe dist/BurdenOver-Linux.zip dist/burden-over-linux \
  --verify-tag --latest --title "Burden Over $VER" --notes "$NOTES"
echo "Publicada la $VER. Las apps instaladas la verán la próxima vez que se abran."
