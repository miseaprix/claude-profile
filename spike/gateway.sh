#!/bin/bash
# écrit la configuration passerelle jetable, clé jamais affichée ni en argument
set -euo pipefail
python3 -I - "$1" <<'P'
import json,os,re,sys,uuid
v={}
for l in open(os.path.expanduser('~/.claude-entreprise.env')):
    m=re.match(r'\s*(?:export\s+)?(\w+)=(.*)',l)
    if m: v[m[1]]=m[2].strip().strip('"\'')
d=sys.argv[1]+'/configLibrary'; os.umask(0o077); os.makedirs(d,exist_ok=True); i=str(uuid.uuid4())
json.dump(dict(inferenceProvider='gateway',inferenceGatewayBaseUrl=v['ANTHROPIC_BASE_URL'],inferenceGatewayApiKey=v['ANTHROPIC_AUTH_TOKEN'],inferenceCredentialKind='static'),open(f'{d}/{i}.json','w'))
json.dump(dict(appliedId=i,entries=[dict(id=i,name='Default')]),open(d+'/_meta.json','w'))
P
