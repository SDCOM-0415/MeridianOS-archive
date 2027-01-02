#include "dev_receipt.h"
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

enum { DIR = 0x19, TARGET = 0x21 };
static const char claim[] = "opt/org.meridianos/dev-receipt-v1";
static uint8_t directory[4+128*64], src[512], signature[4];
static size_t pos;
static uint16_t which;
static unsigned calls, bytes;
uint8_t os_in8(uint16_t port) {
    assert(port==0x511);
    ++bytes;
    switch(which) {
    case 0: assert(pos<4); return signature[pos++];
    case DIR: assert(pos<sizeof directory); return directory[pos++];
    case TARGET: assert(pos<sizeof src); return src[pos++];
    default: assert(0); return 0;
    }
}
void os_out16(uint16_t port,uint16_t sel) {
    assert(port==0x510);
    which=sel; pos=0; ++calls;
}
static void num(uint8_t *p,uint32_t n) {
    p[0]=n>>24; p[1]=n>>16; p[2]=n>>8; p[3]=n;
}
static uint8_t *row(unsigned i,uint16_t sel,uint32_t len,const char *name) {
    uint8_t *p=directory+4+64*i;
    num(p,len); p[4]=sel>>8; p[5]=sel;
    memcpy(p+8,name,strlen(name)+1); return p;
}
int main(void) {
    struct os_installed_dev_receipt_v1 out;
    for (unsigned t=0;t<13;++t) {
        memset(directory,0,sizeof directory); memcpy(signature,"QEMU",4);
        memset(&out,0xff,sizeof out); num(directory,2);
        for(size_t j=0;j<sizeof src;++j) src[j]=(uint8_t)(j+j/251+1);
        row(0,0x20,1,"other");
        uint8_t *p=row(1,TARGET,sizeof src,claim);
        calls=bytes=0;
        switch(t) {
        case 0: break;
        case 1: signature[0]='X'; break;
        case 2: num(directory,0); break;
        case 3: num(directory,129); break;
        case 4: p[8]='x'; break;
        case 5: num(p,511); break;
        case 6: num(p,513); break;
        case 7: p[4]=0x40; break;
        case 8: p[5]=0x1f; break;
        case 9: p[7]=1; break;
        case 10: row(0,0x20,sizeof src,claim); break;
        case 11: row(0,TARGET,1,"other"); break;
        case 12: p[63]=1; break;
        }
        assert(os_installed_dev_receipt_v1(&out)==(t==0));
        if (!t) {assert(calls==3 && bytes==4+4+128+512);assert(!memcmp(&out,src,512));}
        else {
            assert(calls<3 && bytes<=4+4+128);
            const uint8_t *p=(const uint8_t*)&out;
            for(size_t j=0;j<sizeof out;++j) assert(p[j]==0);
        }
    }
    calls=bytes=0;
    assert(!os_installed_dev_receipt_v1(NULL) && !calls && !bytes);
    puts("PASS 14/14");
}
