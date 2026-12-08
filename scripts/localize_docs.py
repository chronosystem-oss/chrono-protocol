#!/usr/bin/env python3
#
# chrono-protocol
# localize_docs.py
#
# Created by Kimiharu Miyakoshi on 2026/10/29.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

"""Render reviewed localized guide text and preserve exact executable recipes. No network IO."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re

ROOT=Path(__file__).resolve().parents[1]
LABELS={'en':'English','ja':'日本語','fr':'Français','es':'Español','ar':'العربية','zh-Hans':'简体中文','zh-Hant':'繁體中文'}
KEEP_JA={'README.md','docs/USAGE.md','docs/PACKAGES.md','docs/BENCHMARKS.md','docs/LAYOUT.md','examples/README.md'}
TEXT={
'ja': ['文書一覧','この言語版は意味を揃えた簡潔な案内です。詳細な経緯・測定表は英語正本を参照し、実行コードとコマンドは原文を保持します。','英語正本','必須の契約・注意','共通の実行例・図（原文）','関連資料','文書の対象と保守方針','資料','状態'],
'fr': ['Documentation','Cette édition localisée est concise. Le détail historique et les tableaux exhaustifs restent dans la référence anglaise ; code et commandes sont conservés à l’identique.','Référence anglaise','Contrats et précautions','Exemples et diagrammes communs (originaux)','Références','Portée et maintenance documentaire','Document','Statut'],
'es': ['Documentación','Esta edición localizada es concisa. El contexto histórico y las tablas exhaustivas están en la referencia inglesa; código y comandos se conservan sin cambios.','Referencia inglesa','Contratos y precauciones','Ejemplos y diagramas comunes (originales)','Referencias','Alcance y mantenimiento documental','Documento','Estado'],
'ar': ['الوثائق','هذه نسخة محلية موجزة. تبقى التفاصيل التاريخية والجداول الشاملة في المرجع الإنجليزي؛ تُحفظ الشيفرة والأوامر كما هي.','المرجع الإنجليزي','العقود والاحتياطات','أمثلة ومخططات مشتركة بالنص الأصلي','المراجع','نطاق الوثائق وصيانتها','الوثيقة','الحالة'],
'zh-Hans': ['文档目录','此语言版为含义一致的简明指南。详细历史与完整测量表见英文正本；代码和命令保持原样。','英文正本','必要契约与注意事项','共用运行示例与图（原文）','相关文档','文档范围与维护政策','文档','状态'],
'zh-Hant': ['文件目錄','此語言版為含義一致的簡明指南。詳細歷史與完整測量表見英文正本；程式碼和命令保持原樣。','英文正本','必要契約與注意事項','共用執行範例與圖（原文）','相關文件','文件範圍與維護政策','文件','狀態']}
NAV=re.compile(r'<!-- doc-languages:start -->.*?<!-- doc-languages:end -->\n?',re.S)

def locale_path(path,locale):
    p=Path(path)
    return p if locale=='en' else p.with_name(p.stem+'.'+locale+p.suffix)

def relative(source,target):
    return Path(os.path.relpath(target,Path(source).parent)).as_posix()

def source_text(text):
    return NAV.sub('',text)

def nav(path,source,locale,locales):
    values=[]
    for lang in locales:
        label=LABELS[lang]
        values.append('**'+label+'**' if lang==locale else '['+label+']('+relative(path,locale_path(source,lang))+')')
    index=locale_path('docs/README.md',locale)
    label='Documentation' if locale=='en' else TEXT[locale][0]
    return '<!-- doc-languages:start -->\n'+' | '.join(values)+'\n\n['+label+']('+relative(path,index)+')\n<!-- doc-languages:end -->\n'

def add_nav(text,block):
    text=source_text(text)
    text=re.sub(r'^.*(?:\*\*English\*\* \| \[日本語\]|\[English\]\([^\n]+\) \| \*\*日本語\*\*).*\n','',text,flags=re.M)
    first,_,rest=text.partition('\n')
    return first+'\n\n'+block+'\n'+rest.lstrip('\n')

def render(root):
    config=json.loads((root/'docs/i18n/catalog.json').read_text())
    docs=config['documents']; locales=config['locales']; outputs={}; records=[]
    # English originals and existing full Japanese guides are maintained manually.
    for source,item in docs.items():
        original=source_text((root/source).read_text())
        code=re.findall(r'^```[^\n]*\n.*?^```',original,re.M|re.S)
        digest=hashlib.sha256(original.encode()).hexdigest()
        if item.get('reviewedSourceSHA256') != digest:
            raise ValueError('Review all locale editions before updating source hash: '+source)
        outputs[source]=add_nav(original,nav(source,source,'en',locales))
        links=re.findall(r'\[([^\]]+)\]\(([^)]+)\)',re.sub(r'^```[^\n]*\n.*?^```','',original,flags=re.M|re.S))
        for lang in locales[1:]:
            target=locale_path(source,lang).as_posix(); labels=TEXT[lang]
            if lang=='ja' and source in KEEP_JA:
                content=add_nav((root/target).read_text(),nav(target,source,lang,locales))
                edition='maintained-full-guide'
            else:
                content='# '+item['titles'][lang]+'\n\n'+nav(target,source,lang,locales)
                content+='\n> '+labels[1]+'\n\n'
                content+='['+labels[2]+']('+relative(target,source)+') · '+item.get('reviewedOn','2026-10-29')+'\n\n'
                content+=item['text'][lang].strip()+'\n'
                if item['concepts']:
                    content+='\n## '+labels[3]+'\n\n'+'\n\n'.join(config['concepts'][c][lang] for c in item['concepts'])+'\n'
                if code:
                    content+='\n## '+labels[4]+'\n\n'
                    for block in code:
                        content+=('<div dir="ltr">\n\n' if lang=='ar' else '')+block+'\n'+('\n</div>\n' if lang=='ar' else '')+'\n'
                related=[]; seen=set()
                for name,url in links:
                    if re.match(r'^[A-Za-z][\w+.-]*:',url) or url.startswith('#'):continue
                    base=url.split('#')[0]
                    resolved=(Path(source).parent/base).as_posix()
                    resolved=os.path.normpath(resolved)
                    if not base or resolved in seen:continue
                    seen.add(resolved)
                    if resolved in docs:
                        dest=locale_path(resolved,lang);label=docs[resolved]['titles'][lang]
                    else: dest=Path(resolved);label='`'+dest.name+'`'
                    related.append('- ['+label+']('+relative(target,dest)+')')
                if related:content+='\n## '+labels[5]+'\n\n'+'\n'.join(related)+'\n'
                if lang=='ar':content='<div dir="rtl">\n\n'+content+'\n</div>\n'
                edition='localized-concise-guide-with-verbatim-recipes'
            outputs[target]=content
            records.append({'source':source,'locale':lang,'path':target,'sourceSHA256':digest,'edition':edition,'codeBlocks':len(code) if edition.startswith('localized') else None})
    for lang in locales:
        target=locale_path('docs/README.md',lang).as_posix()
        title='Documentation' if lang=='en' else TEXT[lang][0]
        content='# '+title+'\n\n'+nav(target,'docs/README.md',lang,locales)+'\n'
        content+=('Start with the first conversation, then the platform guide, usage contract and release gates. English is the detailed reference; localized concise editions retain safety requirements and exact recipes.\n' if lang=='en' else TEXT[lang][1]+'\n')
        content+='\n| '+('Document' if lang=='en' else TEXT[lang][7])+' | `path` |\n| --- | --- |\n'
        ordered=[name for name in ['docs/GETTING-STARTED.md','examples/README.md','docs/USAGE.md','docs/PACKAGES.md','docs/TROUBLESHOOTING.md'] if name in docs]
        ordered+=list(x for x in docs if x not in ordered)
        for source in ordered:
            title=(root/source).read_text().splitlines()[0].lstrip('# ') if lang=='en' else docs[source]['titles'][lang]
            content+='| ['+title+']('+relative(target,locale_path(source,lang))+') | `'+source+'` |\n'
        content+='\n['+('Documentation policy and inventory' if lang=='en' else TEXT[lang][6])+']('+relative(target,Path('docs/DOCUMENTATION.md'))+')\n'
        if lang=='ar':content='<div dir="rtl">\n\n'+content+'\n</div>\n'
        outputs[target]=content
    # Hash the normalized English content after its managed obsolete nav cleanup.
    for record in records:
        record['sourceSHA256']=hashlib.sha256(source_text(outputs[record['source']]).encode()).hexdigest()
    outputs['docs/i18n/manifest.json']=json.dumps({'schemaVersion':1,'updatedOn':'2026-10-29','locales':locales,'sourceLanguage':'en','records':records,'legalAndUpstreamOriginalsUnmodified':True,'independentNativeLanguageReviewPerformed':False},ensure_ascii=False,indent=2)+'\n'
    return outputs

def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--check',action='store_true');args=p.parse_args()
    changed=[]
    for name,text in render(ROOT).items():
        path=ROOT/name
        if not path.is_file() or path.read_text()!=text:
            changed.append(name)
            if not args.check:path.parent.mkdir(parents=True,exist_ok=True);path.write_text(text)
    if args.check and changed:raise SystemExit('Documentation drift: '+', '.join(changed))
    print(json.dumps({'documents':len(render(ROOT)),'checkOnly':args.check,'changed':len(changed)}))

if __name__=='__main__':main()
