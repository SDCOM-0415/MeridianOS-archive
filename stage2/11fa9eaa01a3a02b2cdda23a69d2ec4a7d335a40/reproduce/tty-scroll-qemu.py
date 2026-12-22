#!/usr/bin/env python3
"""Exercise real GOP and VBE output using COM1, QMP screenshots, and boot media."""
import argparse
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import threading
import time
from PIL import Image, ImageChops

a=argparse.ArgumentParser()
a.add_argument('--firmware',choices=('bios','uefi'),required=True)
a.add_argument('--iso',type=Path,required=True)
a.add_argument('--out',type=Path,required=True)
a.add_argument('--ovmf-code',type=Path)
a.add_argument('--ovmf-vars',type=Path)
a.add_argument('--probe',action='store_true',help='Wait for the test-only mark immediately after the old full-frame clear')
a=a.parse_args()
a.out=a.out.resolve()
a.out.mkdir(parents=True,exist_ok=True)
def frame_equals(im1,im2):
    return im1.size==im2.size and ImageChops.difference(im1,im2).getbbox() is None
def foreground(im):
    bg=im.getpixel((0,0))
    colors=im.getcolors(1024)
    return sum(count for count,color in colors if color!=bg)
def serial_contains(log,needle):
    end=time.monotonic()+45
    while time.monotonic()<end:
        if needle in log: return
        time.sleep(.025)
    raise RuntimeError(f'No serial marker {needle!r}, tail={log[-480:]!r}')
with tempfile.TemporaryDirectory(prefix='mscroll-') as td:
    tmp=Path(td)
    rx,tx=tmp/'from-guest',tmp/'to-guest'
    os.mkfifo(tx,0o600)
    args=['qemu-system-x86_64','-machine','q35,accel=tcg','-m','256',
          '-display','none','-no-reboot','-boot','d','-cdrom',str(a.iso.resolve()),
          '-qmp','stdio','-monitor','none','-nic','none',
          '-chardev',f'pipe,id=tty,path={tmp}/tty',
          '-serial','chardev:tty',
          '-debugcon',f'file:{tmp}/probe','-S']
    if a.firmware=='uefi':
        shutil.copyfile(a.ovmf_vars,tmp/'vars.fd')
        args+=['-drive',f'if=pflash,format=raw,readonly=on,file={a.ovmf_code}',
               '-drive',f'if=pflash,format=raw,file={tmp}/vars.fd']
    tx.rename(tmp/'tty.in')
    rx=tmp/'tty.out'
    os.mkfifo(rx,0o600)
    print('QEMU:',args,flush=True)
    with (a.out/'qemu.stderr.log').open('wb') as stderr:
        p=subprocess.Popen(args,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=stderr)
        log=bytearray()
        thread=None
        try:
            serout=os.open(rx,os.O_RDWR)
            serin=os.open(tmp/'tty.in',os.O_RDWR|os.O_NONBLOCK)
            def send(d):
                assert p.poll() is None
                assert os.write(serin,d)==len(d)
            def drain():
                while True:
                    try: d=os.read(serout,16384)
                    except OSError: return
                    if not d: return
                    log.extend(d)
            thread=threading.Thread(target=drain,daemon=True)
            thread.start()
            f=p.stdout
            assert 'QMP' in json.loads(f.readline())
            ident=0
            def qmp(cmd, **parameters):
                global ident
                ident+=1
                p.stdin.write(json.dumps(dict(execute=cmd,arguments=parameters,id=ident)).encode()+b'\n')
                p.stdin.flush()
                while True:
                    r=json.loads(f.readline())
                    if r.get('id')==ident:
                        if 'error' in r: raise RuntimeError(r)
                        return r['return']
            def cap(name):
                path=tmp/'snap.ppm'
                qmp('screendump',filename=str(path))
                with Image.open(path) as im:
                    rgb=im.convert('RGB')
                rgb.save(a.out/f'{name}.png',optimize=True)
                return rgb
            def wait_new(needle, mark):
                end=time.monotonic()+90
                while time.monotonic()<end:
                    pos=log.find(needle,mark)
                    if pos>=0: return pos+len(needle)
                    if p.poll() is not None: break
                    time.sleep(.015)
                raise RuntimeError(f'No {needle!r} after offset {mark}; tail={log[-600:]!r}')
            def type_line(line):
                for b in line+b'\r':
                    send(bytes([b]))
                    time.sleep(.002)
            def cmd(line,prompt=b'TTY1 OS:/> '):
                start=len(log)
                type_line(line)
                sent=wait_new(line+b'\r\n',start)
                wait_new(prompt,sent)
            qmp('qmp_capabilities')
            qmp('cont')
            serial_contains(log,b'TTY1 OS:/> ')
            sig=b'GOP ' if a.firmware=='uefi' else b'VBE '
            assert re.search(sig+rb'\d+x\d+ pitch=',log), log[:1000]
            cmd(b'lang en')
            cmd(b'clear')
            start=cap('01-cleared')
            print('Resolution and cleared text pixels:', start.size,foreground(start),flush=True)
            if a.probe:
                probe=tmp/'probe'
                for i in range(8):
                    mark=len(log)
                    type_line(b'help')
                    end=time.monotonic()+40
                    while time.monotonic()<end:
                        if probe.stat().st_size or b'TTY1 OS:/> ' in log[mark:]: break
                        time.sleep(.01)
                    if probe.stat().st_size: break
                assert probe.read_bytes()==b'!'
                im=cap('02-baseline-clear-window')
                print('Baseline intermediate foreground pixels:',foreground(im),flush=True)
                assert foreground(im)==0, 'expected an empty scanout between full clear and repaint'
            else:
                for i in range(8): cmd(b'help')
                for i in range(15):
                    cmd(b'write /SCROLL '+('ScrollLine%02d '%i).encode()+b'pgypgy-'*14)
                    cmd(b'cat /SCROLL')
                cmd(b'help mkdir')
                scroll=cap('02-scrolled')
                print('After 8 help calls and 15 wide lines; text pixels:',foreground(scroll),flush=True)
                assert foreground(scroll)>5000 and not frame_equals(scroll,start)
                off=len(log); send(b'\x1d2'); wait_new(b'TTY2 OS:/> ',wait_new(b'[VT2]',off))
                cmd(b'clear',b'TTY2 OS:/> ')
                cmd(b'help date',b'TTY2 OS:/> ')
                vt2=cap('03-tty2')
                assert 0<foreground(vt2)<foreground(scroll)
                off=len(log)
                qmp('send-key',keys=[{'type':'qcode','data':'alt'},{'type':'qcode','data':'f1'}], **{'hold-time':70})
                wait_new(b'TTY1 OS:/> ',wait_new(b'[VT1]',off))
                back=cap('04-tty1-restored')
                assert frame_equals(scroll,back), 'TTY1 replay differs from incremental redraw'
                off=len(log); send(b'\x1d2'); wait_new(b'TTY2 OS:/> ',wait_new(b'[VT2]',off))
                assert frame_equals(vt2,cap('05-tty2-restored')), 'TTY2 restore lost state'
                off=len(log); send(b'\x1d1'); wait_new(b'TTY1 OS:/> ',wait_new(b'[VT1]',off))
                cmd(b'clear')
                assert frame_equals(start,cap('06-cleared-again')), 'clear left pixels or moved cursor'
                for i in range(15):
                    mark=('ScrollLine%02d '%i).encode()+b'pgypgy-'*14
                    assert log.count(b'\r\n'+mark+b'\r\n')==1,(i,log.count(mark))
                print('PASS: 15 numbered/wrapped outputs complete, both VT replays and clear are pixel-exact.',flush=True)
        finally:
            p.terminate()
            try: p.wait(timeout=8)
            except subprocess.TimeoutExpired: p.kill();p.wait()
            if thread: thread.join(timeout=2)
            (a.out/'serial.log').write_bytes(log)
