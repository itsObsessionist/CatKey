#!/bin/bash
# Gives the website's scripts and styles a version mark (?v=...), so a browser that has
# kept older copies loads the new ones together, never a mix of old and new.
# Run after changing anything in docs/ (or let the site workflow do it).
set -e
cd "$(dirname "$0")/../docs"
V="$(cat index.html site.js site.css mascot.css js/*.js | sed -E "s/\?v=[0-9a-f]+//g" | sha1sum | cut -c1-10)"
sed -i -E "s#href=\"(mascot|site)\.css(\?v=[0-9a-f]+)?\"#href=\"\1.css?v=$V\"#g; s#src=\"site\.js(\?v=[0-9a-f]+)?\"#src=\"site.js?v=$V\"#" index.html
sed -i -E "s#from '\./js/([a-z]+)\.js(\?v=[0-9a-f]+)?'#from './js/\1.js?v=$V'#g" site.js
echo "site files marked v=$V"
