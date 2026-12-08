#
# chrono-protocol
# test_android_examples.py
#
# Created by Kimiharu Miyakoshi on 2026/10/29.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

"""Android example input snapshots and exact dedicated-emulator ownership; no device IO."""
import hashlib
import importlib.util
import io
from pathlib import Path
import tempfile
import types
import unittest
from unittest import mock
import zipfile

ROOT=Path(__file__).resolve().parents[2]
def load(name,path):
    spec=importlib.util.spec_from_file_location(name,ROOT/path)
    module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module);return module
BUILD=load('chrono_android_example_build','examples/android/build.py')
CHECK=load('chrono_android_example_check','examples/android/check.py')


def archive_bytes(name='classes.jar',content=b'accepted candidate'):
    stream=io.BytesIO()
    with zipfile.ZipFile(stream,'w') as archive:archive.writestr(name,content)
    return stream.getvalue()


class AndroidExampleTests(unittest.TestCase):
    def setUp(self):
        self.temp=tempfile.TemporaryDirectory();self.addCleanup(self.temp.cleanup)
        self.root=Path(self.temp.name)
    def test_replaced_original_aar_cannot_change_extracted_verified_bytes(self):
        accepted=archive_bytes();path=self.root/'candidate.aar';path.write_bytes(accepted)
        validate=BUILD.validate_consumer_archive
        def replace_after_hash(stream):
            path.write_bytes(archive_bytes(content=b'replaced after digest check'))
            validate(stream)
        with mock.patch.object(BUILD,'validate_consumer_archive',side_effect=replace_after_hash):
            BUILD.extract_verified_aar(path,hashlib.sha256(accepted).hexdigest(),self.root/'extracted')
        self.assertEqual((self.root/'extracted/classes.jar').read_bytes(),b'accepted candidate')
    def test_wrong_digest_does_not_extract(self):
        path=self.root/'candidate.aar';path.write_bytes(archive_bytes())
        with self.assertRaisesRegex(ValueError,'digest mismatch'):
            BUILD.extract_verified_aar(path,'0'*64,self.root/'extracted')
        self.assertFalse((self.root/'extracted').exists())
    def test_verified_digest_does_not_bypass_unsafe_zip_path_guard(self):
        bad=archive_bytes('../outside',b'unsafe');path=self.root/'bad.aar';path.write_bytes(bad)
        with self.assertRaisesRegex(ValueError,'unsafe consumer'):
            BUILD.extract_verified_aar(path,hashlib.sha256(bad).hexdigest(),self.root/'extracted')
        self.assertFalse((self.root/'outside').exists())
        self.assertFalse((self.root/'extracted').exists())
    def test_physical_serial_is_rejected_before_adb(self):
        with mock.patch.object(CHECK.subprocess,'check_output') as run:
            with self.assertRaisesRegex(ValueError,'emulator serial'):
                CHECK.run_check('physical-phone',Path('dummy.apk'),Path('adb'))
            run.assert_not_called()
    def test_personal_avd_is_rejected_before_package_or_file_operations(self):
        with mock.patch.object(CHECK.subprocess,'check_output',return_value='Everyday_Phone\nOK\n') as run:
            with self.assertRaisesRegex(ValueError,'AVD required'):
                CHECK.run_check('emulator-5554',Path('dummy.apk'),Path('adb'))
            self.assertEqual(run.call_count,1)
            self.assertEqual(run.call_args.args[0][-3:],['emu','avd','name'])
    SUMMARY='Security features verified · safety number · call key · key update · group of 3 · KeyPackage cleanup · sealed envelope'
    STEPS=['1/6 Safety number: 60 digits match','2/6 Call key: 32-byte key at epoch 1',
           '3/6 Key update: epoch 1 → 2 (status 4)','4/6 Group of 3: removed (status 2)',
           '5/6 Unused KeyPackages: 3 listed (status 6)','6/6 Sealed envelope: key (1216 bytes) verified (status 3)']
    def fake_adb(self,preexisting=False,steps=None,summary_on_screen=True):
        calls=[]
        xml='<hierarchy><node text="Run encrypted conversation" bounds="[0,0][200,80]" enabled="true"/>' \
            '<node text="Run security features" bounds="[0,90][200,170]" enabled="true"/>' \
            '<node text="Session established · reply verified"/>' \
            +('<node text="'+self.SUMMARY+'"/>' if summary_on_screen else '')+'</hierarchy>'
        logcat='--------- beginning of main\n'+'\n'.join((steps or self.STEPS)+[self.SUMMARY])+'\n'
        def call(command,**kwargs):
            args=command[3:];calls.append(args)
            if args==['emu','avd','name']:return 'Chrono_Protocol_Native_20261028\nOK\n'
            if args[:4]==['shell','pm','list','packages']:
                return 'package:'+CHECK.PACKAGE+'\n' if preexisting else ''
            if args[:2]==['shell','cat']:return xml
            if args[:2]==['logcat','-d']:return logcat
            return ''
        return calls,call
    def test_preexisting_example_is_preserved(self):
        calls,fake=self.fake_adb(preexisting=True)
        with mock.patch.object(CHECK.subprocess,'check_output',side_effect=fake):
            with self.assertRaisesRegex(RuntimeError,'preexisting example'):
                CHECK.run_check('emulator-5554',Path('dummy.apk'),Path('adb'))
        self.assertEqual(len(calls),2)
    def test_dump_and_cleanup_use_only_fresh_owned_uuid_path(self):
        calls,fake=self.fake_adb();owned='/sdcard/chrono-example-'+('a'*32)+'.xml'
        with mock.patch.object(CHECK.subprocess,'check_output',side_effect=fake), \
             mock.patch.object(CHECK.uuid,'uuid4',return_value=types.SimpleNamespace(hex='a'*32)), \
             mock.patch('builtins.print'):
            CHECK.run_check('emulator-5554',Path('dummy.apk'),Path('adb'))
        dumps=[args for args in calls if args[:3]==['shell','uiautomator','dump']]
        # Conversation: 2 runs x (find button + result); features: 2 runs x (find button + result).
        self.assertEqual(len(dumps),8)
        self.assertEqual(calls.count(['logcat','-c']),2)
        self.assertTrue(all(args[-1]==owned for args in dumps))
        self.assertIn(['shell','rm','-f',owned],calls)
        self.assertNotIn(['shell','rm','-f','/sdcard/chrono-example.xml'],calls)
        self.assertEqual(calls[-1],['uninstall',CHECK.PACKAGE])
    def run_features_expecting(self,message,**fake_options):
        calls,fake=self.fake_adb(**fake_options)
        with mock.patch.object(CHECK.subprocess,'check_output',side_effect=fake), \
             mock.patch('builtins.print'):
            with self.assertRaisesRegex(RuntimeError,message):
                CHECK.run_check('emulator-5554',Path('dummy.apk'),Path('adb'))
        self.assertEqual(calls[-1],['uninstall',CHECK.PACKAGE])
    def test_step_line_with_private_looking_digits_fails(self):
        leaked=self.STEPS[:5]+['6/6 Sealed envelope: mailbox 123456']
        self.run_features_expecting('private material',steps=leaked)
        self.run_features_expecting('private material',steps=self.STEPS[:5]+['6/6 secret [12, 34]'])
    def test_missing_last_step_fails(self):
        self.run_features_expecting('unexpected step lines',steps=self.STEPS[:5])
    def test_missing_summary_on_screen_fails(self):
        self.run_features_expecting('summary not on screen',summary_on_screen=False)
    def test_failed_ui_run_cleans_only_its_installation_and_uuid_dump(self):
        calls,fake=self.fake_adb()
        def fail_dump(command,**kwargs):
            if command[3:6]==['shell','uiautomator','dump']:
                calls.append(command[3:]);raise RuntimeError('injected dump failure')
            return fake(command,**kwargs)
        with mock.patch.object(CHECK.subprocess,'check_output',side_effect=fail_dump):
            with self.assertRaisesRegex(RuntimeError,'injected dump failure'):
                CHECK.run_check('emulator-5554',Path('dummy.apk'),Path('adb'))
        cleanup=next(args for args in calls if args[:3]==['shell','rm','-f'])
        self.assertRegex(cleanup[-1],r'^/sdcard/chrono-example-[a-f0-9]{32}\.xml$')
        self.assertEqual(calls[-1],['uninstall',CHECK.PACKAGE])
