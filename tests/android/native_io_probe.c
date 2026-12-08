/* Created by Kimiharu Miyakoshi on 2026/10/29.
 * Copyright © 2003-2026 Chronosystem Co., Ltd. SPDX-License-Identifier: MIT
 * Test APK only: numeric FD/errno diagnostics on its newly created dummy path. */
#include <jni.h>
#include <errno.h>
#include <fcntl.h>
#include <linux/fs.h>
#include <stdlib.h>
#include <string.h>
#include <sys/syscall.h>
#include <unistd.h>

JNIEXPORT jint JNICALL Java_jp_co_chrono_protocol_NativeBridgeProbe_filesystemProbe(
        JNIEnv *env, jclass cls, jbyteArray input) {
    (void)cls;
    const jsize len = (*env)->GetArrayLength(env,input);
    if (len <= 0 || len > 4096) return 90001;
    char *path = calloc((size_t)len+1,1);
    if (!path) return 90002;
    (*env)->GetByteArrayRegion(env,input,0,len,(jbyte *)path);
    if ((*env)->ExceptionCheck(env)) { free(path); return 90003; }
    int fd = open("/",O_PATH|O_DIRECTORY|O_CLOEXEC|O_NOFOLLOW), result=0, stage=1;
    if(fd<0){result=stage*1000+errno;free(path);return result;}
    char *save=NULL;
    for(char *name=strtok_r(path,"/",&save);name;name=strtok_r(NULL,"/",&save)) {
        stage++;
        int next=openat(fd,name,O_PATH|O_DIRECTORY|O_CLOEXEC|O_NOFOLLOW);
        if(next<0){result=stage*1000+errno;goto done;}
        close(fd);fd=next;
    }
    stage=20;
    int readable=openat(fd,".",O_RDONLY|O_DIRECTORY|O_CLOEXEC|O_NOFOLLOW);
    if(readable<0){result=stage*1000+errno;goto done;}
    close(fd);fd=readable;
    stage=21;
    int source=openat(fd,"ダミー.data",O_RDONLY|O_CLOEXEC|O_NOFOLLOW);
    if(source<0){result=stage*1000+errno;goto done;}
    close(source);
    stage=22;
    int output=openat(fd,".native-io-probe",O_CREAT|O_EXCL|O_WRONLY|O_CLOEXEC|O_NOFOLLOW,0600);
    if(output<0){result=stage*1000+errno;goto done;}
    stage=23;
    if(write(output,"x",1)!=1 || fsync(output)!=0)result=stage*1000+errno;
    close(output);
    if(result)goto remove;
    stage=24;
    if(syscall(SYS_renameat2,fd,".native-io-probe",fd,".native-io-probe-final",RENAME_NOREPLACE)!=0)result=stage*1000+errno;
    stage=25;
    if(!result && fsync(fd)!=0)result=stage*1000+errno;
    unlinkat(fd,".native-io-probe-final",0);
remove:
    unlinkat(fd,".native-io-probe",0);
done:
    close(fd);free(path);return result;
}
