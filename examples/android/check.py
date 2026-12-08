#!/usr/bin/env python3
#
# chrono-protocol
# check.py
#
# Created by Kimiharu Miyakoshi on 2026/10/29.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

"""Explicit dedicated-emulator UI smoke test; refuses real devices/preexisting app data."""
import argparse
import json
import os
from pathlib import Path
import re
import subprocess
import time
import uuid
import xml.etree.ElementTree as ET

PACKAGE='jp.co.chrono.examples.protocol'


def run_check(serial, apk, adb):
    if not re.fullmatch(r'emulator-[0-9]+',serial):
        raise ValueError('dedicated emulator serial required')
    def call(*args):
        return subprocess.check_output([str(adb),'-s',serial,*args],text=True)
    # An emulator serial alone can still target somebody's everyday AVD.
    names=[line.strip() for line in call('emu','avd','name').splitlines()
           if line.strip() and line.strip()!='OK']
    if len(names)!=1 or not re.fullmatch(r'Chrono_Protocol_Native_[A-Za-z0-9_-]+',names[0]):
        raise ValueError('dedicated Chrono_Protocol_Native_* AVD required')
    if ('package:'+PACKAGE) in call('shell','pm','list','packages',PACKAGE).splitlines():
        raise RuntimeError('preexisting example found; preserve it and stop')
    xml_path='/sdcard/chrono-example-'+uuid.uuid4().hex+'.xml'
    installed=False
    try:
        call('install','-t',str(apk)); installed=True
        call('shell','am','start','-n',PACKAGE+'/jp.co.chrono.examples.DemoActivity')
        def nodes():
            call('shell','uiautomator','dump',xml_path)
            return list(ET.fromstring(call('shell','cat',xml_path)).iter('node'))
        for attempt in range(2):
            button=next(n for n in nodes() if n.get('text')=='Run encrypted conversation')
            x1,y1,x2,y2=map(int,re.findall(r'[0-9]+',button.get('bounds')))
            call('shell','input','tap',str((x1+x2)//2),str((y1+y2)//2))
            deadline=time.monotonic()+20
            while True:
                current=nodes()
                if any('Session established' in n.get('text','') for n in current): break
                if time.monotonic()>deadline: raise RuntimeError('example failed/timed out')
                time.sleep(.2)
            if next(n for n in current if n.get('text')=='Run encrypted conversation').get('enabled')!='true':
                raise RuntimeError('example button not reenabled')
        # Security features: logcat is cleared before each tap, so only this run's lines count.
        feature_lines=[]
        for attempt in range(2):
            call('logcat','-c')
            button=next(n for n in nodes() if n.get('text')=='Run security features')
            x1,y1,x2,y2=map(int,re.findall(r'[0-9]+',button.get('bounds')))
            call('shell','input','tap',str((x1+x2)//2),str((y1+y2)//2))
            deadline=time.monotonic()+30
            while True:
                logged=call('logcat','-d','-v','raw','-s','ChronoExample:I').splitlines()
                logged=[line for line in logged if line and not line.startswith('-')]
                if any(line.startswith('Security features') for line in logged): break
                if time.monotonic()>deadline: raise RuntimeError('security features timed out')
                time.sleep(.2)
            if logged[-1]!='Security features verified · safety number · call key · key update · group of 3 · KeyPackage cleanup · sealed envelope':
                raise RuntimeError('security features failed')
            steps=logged[:-1]
            if [line[:4] for line in steps]!=['1/6 ','2/6 ','3/6 ','4/6 ','5/6 ','6/6 ']:
                raise RuntimeError('unexpected step lines')
            # No step line may carry a digit run (safety number) or a byte array (key/state/ciphertext).
            if any(re.search(r'[0-9]{6,}|\[[0-9]',line) for line in logged):
                raise RuntimeError('step line looks like private material')
            current=nodes()
            if not any(n.get('text','')==logged[-1] for n in current):
                raise RuntimeError('summary not on screen')
            if not all(n.get('enabled')=='true' for n in current
                       if n.get('text') in ('Run encrypted conversation','Run security features')):
                raise RuntimeError('buttons not reenabled')
            feature_lines=steps
        print(json.dumps({'example':'android','runs':2,'featureRuns':2,'featureLines':feature_lines,'passed':True},ensure_ascii=False))
    finally:
        call('shell','rm','-f',xml_path)
        if installed: call('uninstall',PACKAGE)


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--serial',required=True)
    parser.add_argument('--apk',type=Path,required=True)
    args=parser.parse_args()
    adb=Path(os.environ['ANDROID_HOME'])/'platform-tools/adb'
    run_check(args.serial,args.apk,adb)


if __name__=='__main__':main()
