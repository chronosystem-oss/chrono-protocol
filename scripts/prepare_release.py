#!/usr/bin/env python3
#
# chrono-protocol
# prepare_release.py
#
# Created by Kimiharu Miyakoshi on 2026/10/29.
# Copyright © 2003-2026 Chronosystem Co., Ltd.
# SPDX-License-Identifier: MIT
#

"""Create a reviewable source offer subset and release plan; never publish or sign."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import zipfile
import tarfile
import uuid
from export_public_source import export
from runtime_notices import read_regular
from sign_package import inventory


def validate_targets(value):
    if value.get('schemaVersion') != 1 or not re.fullmatch(r'\d+\.\d+\.\d+(?:-[A-Za-z0-9]+(?:[.-][A-Za-z0-9]+)*)?', value.get('version','')):
        raise ValueError('invalid release version/configuration')
    repo = value['repository']
    for key in ('owner','name'):
        if not re.fullmatch(r'[A-Za-z0-9][A-Za-z0-9_.-]{0,99}',repo[key]):
            raise ValueError('invalid repository identifier')
    if value['npm']['name'] != '@'+repo['owner']+'/'+repo['name']:
        raise ValueError('npm scope/repository mismatch')
    return value


def source_blockers(value):
    """Prerequisites for publishing the source only."""
    result=[]
    for area,field,label in [
        ('repository','ownershipVerified','GitHub owner/repository ownership'),
        ('security','privateVulnerabilityReportingVerified','verified private vulnerability reporting'),
        ('security','responsePolicyApproved','maintainer response policy')]:
        if value[area].get(field) is not True:result.append(label)
    if value.get('sourceLicenseReviewApproved') is not True:result.append('source license review')
    if value.get('publicationAuthorized') is not True:result.append('owner publication decision')
    return result


def package_blockers(value):
    """Further prerequisites for distributing signed platform packages."""
    result=[]
    for area,field,label in [
        ('npm','ownershipVerified','npm scope ownership and trusted publishing'),
        ('maven','namespaceVerified','Maven Central namespace'),
        ('signing','appleIdentityApproved','Apple release identity'),
        ('signing','mavenPGPIdentityApproved','Maven PGP identity')]:
        if value[area].get(field) is not True:result.append(label)
    if not value['signing'].get('artifactPublicKey'):result.append('pinned independent artifact verification key')
    if value.get('distributionLicenseReviewApproved') is not True:result.append('exact distribution-license applicability review')
    return result


def blockers(value):
    return source_blockers(value)+package_blockers(value)


def reviewed_bytes(root, files, name):
    if name not in files:
        raise ValueError('unlisted review input')
    data = read_regular(root, name)
    if hashlib.sha256(data).hexdigest() != files[name]:
        raise ValueError('review input changed during copy')
    return data


def copy_review_tree(root, files, destination, prefix=None):
    """Copy only preflight-inventoried regular bytes into a new owned tree."""
    if destination.exists() or destination.is_symlink():
        raise ValueError('review destination must be fresh')
    names = sorted(name for name in files if prefix is None or name.startswith(prefix + '/'))
    if not names:
        raise ValueError('missing review input subtree')
    destination.mkdir(parents=True)
    for name in names:
        relative = name if prefix is None else name[len(prefix) + 1:]
        data = reviewed_bytes(root, files, name)
        target = destination / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        with target.open('xb') as output:
            output.write(data)
    if inventory(root) != files:
        raise ValueError('review input tree changed during copy')


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--version',required=True)
    parser.add_argument('--apple-package',type=Path)
    parser.add_argument('--maven-repository',type=Path)
    parser.add_argument('--web-tarball',type=Path)
    args=parser.parse_args();root=Path(__file__).resolve().parents[1]
    if any([args.apple_package,args.maven_repository,args.web_tarball]) and not all([args.apple_package,args.maven_repository,args.web_tarball]):
        raise ValueError('supply all platform payloads together')
    config=validate_targets(json.loads((root/'release/targets.json').read_text()))
    if args.version!=config['version']:raise ValueError('version must match reviewed targets.json')
    if args.apple_package:
        apple_files=inventory(args.apple_package)
        maven_files=inventory(args.maven_repository)
        if args.web_tarball.suffix != '.tgz':
            raise ValueError('npm review input must be a .tgz tarball')
        web_data=read_regular(args.web_tarball.parent,args.web_tarball.name)
    output=root/'.cache/release-preparation'/uuid.uuid4().hex;output.mkdir(parents=True,mode=0o700)
    source=root/'.cache/public-source'/uuid.uuid4().hex
    # Export only through the reviewed source membership and secret/path guards.
    export(root,source)
    archive=output/('chrono-protocol-source-'+args.version+'.tar.gz')
    with tarfile.open(archive,'w:gz') as target:
        for path in sorted(source.rglob('*')):
            if not path.is_file():continue
            info=target.gettarinfo(str(path),arcname='chrono-protocol/'+path.relative_to(source).as_posix())
            info.uid=info.gid=0;info.uname=info.gname='';info.mtime=0
            with path.open('rb') as data:target.addfile(info,data)
    plan={'version':args.version,'repository':config['repository'],'npm':config['npm'],'maven':config['maven'],
        'sourceArchiveSHA256':hashlib.sha256(archive.read_bytes()).hexdigest(),
        'missingPrerequisites':blockers(config),
        'missingSourcePublicationPrerequisites':source_blockers(config),
        'missingPackageDistributionPrerequisites':package_blockers(config),'sourceSubsetNotCompleteDependencyOffer':True,
        'remoteSettingsVerified':False,'readyForPublicRelease':False,'published':False}
    if args.apple_package:
        artifacts=output/'artifacts';artifacts.mkdir()
        template=reviewed_bytes(args.apple_package,apple_files,'Package.swift').decode('utf-8')
        hashes={}
        for module in ('ChronoMLS','ChronoMedia'):
            archive_name=module+'.xcframework.zip';archive_path=artifacts/archive_name
            with zipfile.ZipFile(archive_path,'x',zipfile.ZIP_DEFLATED) as target:
                prefix='Artifacts/'+module+'.xcframework/'
                members=sorted(name for name in apple_files if name.startswith(prefix))
                if not members:raise ValueError('missing framework review input')
                for name in members:
                    info=zipfile.ZipInfo(module+'.xcframework/'+name[len(prefix):],(2020,1,1,0,0,0))
                    info.compress_type=zipfile.ZIP_DEFLATED;info.external_attr=0o100644<<16
                    target.writestr(info,reviewed_bytes(args.apple_package,apple_files,name))
            checksum=hashlib.sha256(archive_path.read_bytes()).hexdigest();hashes[archive_name]=checksum
            url='https://github.com/'+config['repository']['owner']+'/'+config['repository']['name']+'/releases/download/v'+args.version+'/'+archive_name
            before='.binaryTarget(name: "'+module+'", path: "Artifacts/'+module+'.xcframework")'
            after='.binaryTarget(name: "'+module+'", url: "'+url+'", checksum: "'+checksum+'")'
            if before not in template:raise ValueError('unexpected local SPM template')
            template=template.replace(before,after)
        template=template.replace('.target(name: "ChronoProtocol", dependencies: ["ChronoMLS", "ChronoMedia"],',
            '.target(name: "ChronoProtocol", dependencies: ["ChronoMLS", "ChronoMedia"], path: "packages/apple/Sources/ChronoProtocol",')
        template=template.replace('.testTarget(name: "ChronoProtocolTests", dependencies: ["ChronoProtocol"])',
            '.testTarget(name: "ChronoProtocolTests", dependencies: ["ChronoProtocol"], path: "packages/apple/Tests/ChronoProtocolTests")')
        remote=output/'spm-root-review-template';remote.mkdir()
        (remote/'Package.swift').write_text(template)
        for folder in ('Sources','Tests'):
            copy_review_tree(args.apple_package,apple_files,remote/'packages/apple'/folder,folder)
        copy_review_tree(args.maven_repository,maven_files,artifacts/'maven')
        (artifacts/args.web_tarball.name).write_bytes(web_data)
        if inventory(args.apple_package) != apple_files:
            raise ValueError('Apple review input tree changed during packaging')
        plan['artifactFiles']={p.relative_to(artifacts).as_posix():hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(artifacts.rglob('*')) if p.is_file()}
        plan['spmChecksums']=hashes
        plan['rootSPMManifestRequiresReviewAndCommit']=True
        plan['spmURLsUploadedOrResolved']=False
        plan['releaseIdentitySignaturesApplied']=False
        plan['warning']='Review candidate only. Re-sign with approved identities and regenerate checksums before release.'
    (output/'release-plan.json').write_text(json.dumps(plan,indent=2)+'\n')
    print(output)


if __name__=='__main__':main()
