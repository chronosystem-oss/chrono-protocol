#!/usr/bin/env python3
#
# chrono-protocol
# check_docs.py
#
# Created by Kimiharu Miyakoshi on 2026/10/29.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

"""Check owned guide locale coverage, reviewed source, generated recipes and local links; offline."""
import hashlib
import importlib.util
import json
from pathlib import Path
import re
from urllib.parse import unquote, urlsplit

ROOT=Path(__file__).resolve().parents[1]
EXPECTED=['en','ja','fr','es','ar','zh-Hans','zh-Hant']

def without_code(text):
    return re.sub(r'^```[^\n]*\n.*?^```','',text,flags=re.M|re.S)

def headings(text):
    result=set(); counts={}
    for value in re.findall(r'^#{1,6}\s+(.+?)\s*#*\s*$',without_code(text),re.M):
        value=re.sub(r'<[^>]+>','',value).replace('`','').lower()
        slug=re.sub(r'[^\w\-\s]','',value)
        slug=re.sub(r'\s','-',slug)
        count=counts.get(slug,0);counts[slug]=count+1
        result.add(slug+(('-'+str(count)) if count else ''))
    return result

def check_local_links(root,source,text):
    checked=0
    for _,url in re.findall(r'\[([^\]]+)\]\(([^)]+)\)',without_code(text)):
        parts=urlsplit(url)
        if parts.scheme or parts.netloc:continue
        dest=(root/source).parent.joinpath(unquote(parts.path)).resolve() if parts.path else root/source
        if not dest.is_relative_to(root.resolve()):raise ValueError('escaping link: '+source+' -> '+url)
        if not dest.exists():raise ValueError('missing link: '+source+' -> '+url)
        if parts.fragment and dest.suffix=='.md' and unquote(parts.fragment) not in headings(dest.read_text()):
            raise ValueError('missing anchor: '+source+' -> '+url)
        checked+=1
    return checked

def check(root=ROOT):
    spec=importlib.util.spec_from_file_location('chrono_doc_renderer',root/'scripts/localize_docs.py')
    renderer=importlib.util.module_from_spec(spec);spec.loader.exec_module(renderer)
    config=json.loads((root/'docs/i18n/catalog.json').read_text())
    if config['locales']!=EXPECTED:raise ValueError('locale set differs from documented SafeTap locales')
    for source,item in config['documents'].items():
        if set(item['titles'])!=set(EXPECTED[1:]) or set(item['text'])!=set(EXPECTED[1:]):
            raise ValueError('missing locale text: '+source)
        if any(not item['titles'][lang].strip() or not item['text'][lang].strip() for lang in EXPECTED[1:]):
            raise ValueError('empty localized text: '+source)
        if len(set(item['text'].values()))!=len(EXPECTED)-1:raise ValueError('duplicate locale prose: '+source)
        for name in item['concepts']:
            if set(config['concepts'][name])!=set(EXPECTED[1:]):raise ValueError('concept locale mismatch')
    outputs=renderer.render(root)
    for name,text in outputs.items():
        path=root/name
        if not path.is_file() or path.read_text()!=text:raise ValueError('generated doc drift: '+name)
    publication=json.loads((root/'PUBLICATION.json').read_text())
    allowed=set(publication['files']);expected=set(outputs)|{'docs/i18n/catalog.json','scripts/localize_docs.py','scripts/check_docs.py'}
    missing=expected-allowed
    if missing:raise ValueError('docs missing from public allowlist: '+', '.join(sorted(missing)))
    # All public, owned Markdown must be represented; legal originals are exempt.
    owned={p for p in allowed if p.endswith('.md') and '/vendor/' not in p and not p.startswith('notices/')}
    uncovered=owned-{p for p in outputs if p.endswith('.md')}-{'LICENSE.ja.md'}
    if uncovered:raise ValueError('uncovered owned docs: '+', '.join(sorted(uncovered)))
    count=0
    for path in sorted(owned):count+=check_local_links(root,path,(root/path).read_text())
    manifest=json.loads((root/'docs/i18n/manifest.json').read_text())
    if len(manifest['records'])!=len(config['documents'])*6:raise ValueError('incomplete locale manifest')
    return {'sourceGuides':len(config['documents']),'locales':EXPECTED,'localeEditions':len(manifest['records']),
            'markdownFiles':len(owned),'localLinksChecked':count,'generatedRecipesMatch':True,
            'networkRequests':0,'translationEditorialAudit':False}

if __name__=='__main__':print(json.dumps(check(),ensure_ascii=False,indent=2))
