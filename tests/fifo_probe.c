/* Created by Kimiharu Miyakoshi on 2026/10/29.
 * Copyright © 2003-2026 Chronosystem Co., Ltd. SPDX-License-Identifier: MIT
 * A private FIFO must be rejected without waiting for a writer. */
#define _POSIX_C_SOURCE 200809L
#include "safetap_e2ee_media.h"
#include <assert.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

int main(int argc, char **argv) {
    assert(argc == 2); // Caller supplies a newly owned, empty private directory.
    char input[4096], output[4096];
    assert(snprintf(input,sizeof(input),"%s/input.fifo",argv[1])>0);
    assert(snprintf(output,sizeof(output),"%s/refused",argv[1])>0);
    assert(mkfifo(input,0600)==0);
    uint8_t key[32], binding[65], digest[32]={0};
    memset(key,7,sizeof(key));memset(binding,1,sizeof(binding));
    alarm(3); // Only this fixture process; old blocking implementations fail closed.
    int32_t result=st_e2ee_media_transform_verified(0,0,key,binding,
        (const uint8_t *)input,strlen(input),(const uint8_t *)output,strlen(output),1,digest);
    alarm(0);
    assert(result==1 && access(output,F_OK)!=0);
    assert(unlink(input)==0);
    puts("chrono-protocol FIFO rejection: passed");
}
