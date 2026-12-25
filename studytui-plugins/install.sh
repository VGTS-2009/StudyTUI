#!/bin/sh
# copies all plugins into the app; delete folders you don't want first
cd "$(dirname "$0")" && mkdir -p ~/.studytui/plugins && rm -f ~/.studytui/plugins/*.lua && cp -r core extra study planning utils ~/.studytui/plugins/ && echo "Plugins installed. Restart studytui."
