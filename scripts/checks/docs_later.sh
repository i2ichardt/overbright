#!/bin/bash
# docs_later.sh [repo]: every deferral in the public docs ("comes later", "not yet", "planned", ...) names an open
# issue (docs_later.py, docs-later-phrases.txt, docs-later-allow.txt).
exec python3 -I "$(dirname "$0")/docs_later.py" "$@"
