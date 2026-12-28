from pathlib import Path
import re,hashlib
def check(k,b):print('PASS' if b else 'CHECK',k)
for fw in ('bios','efi'):
 print(fw)
 def read(tag,n='serial.log'):return (Path(fw+'-'+tag)/n).read_text(encoding='utf8',errors='replace')
 live=read('live2')
 fault='fault' if fw=='bios' else 'fault3'
 labels='help version clear uptime date uname whoami hostname env history ps free mem pci rng ticks threads sched disk reboot shutdown fault ls cd pwd cat write mkdir rm cp mv touch edit df lang install upgrade tty echo raw'.split()
 got=set(re.findall(r'TTY[12] OS:[^>\n]*> ([a-z]+)',live+read(fault)))
 print('commands',len(got.intersection(labels)),len(labels),'missing',set(labels)-got)
 for k,ss in {'boot':['MM: self-test passed','MM: high pages self-test passed','PS/2 keyboard ready','AHCI: sd0 unmarked candidate','VBE 1024' if fw=='bios' else 'GOP 1024'],'system':['Meridian OS v0.2.3','Meridian OS x86_64','(RTC)','UTC+08:00','kernel-shell','meridian','DEMO=abc','Variable not set.','History (this terminal)','\x1b[2J'],'resources':['THREAD console','KiB total=','MEM total_pages','caps=','parent=root','isolation=none','unseeded','TICKS ','SCHED demo PASS'],'files':['a.txt\nc.txt\nnew','hello\nhello','one\ntwo','Saved in RAM.','head\nreplaced','Edit cancelled.',"removed 'demo'"],'terminal':['TTY2 canonical','TTY1 OS:/demo> pwd\n/demo','Interrupted','RAW byte=0x5a','editing\n','命令列表','指令清單'],'negative':['Expected a file.','Path not found.','Unknown command.','Installation cancelled.','No supported Meridian OS installation found.'],'power':['Rebooting...','Shutting down...','RAMFS /  0/32']}.items():
  missing=[ascii(x) for x in ss if x not in live]
  check((k,missing),not missing)
 check('live hash',hashlib.sha256((Path(fw+'-volatile2')/'blank-flat.vmdk').read_bytes()).hexdigest()==hashlib.sha256(bytes(256*1024**2)).hexdigest())
 for v in (2,3):
  t='v%d'%v
  check(t+' install','Installation complete.' in read(t+'install') and 'FAT32 DATA (persistent)' in read(t+'cold'))
  s=read(t+'readback')
  check(t+' readback',all(x in s for x in ['zh-CN','v0.2.3','persisted-023','saved-text','EMPTY']) and 'C.TXT' not in s and 'zh-CN' in s.split('lang en')[0])
 check('upgrade','v0.2.2 -> v0.2.3' in read('upgrade') and 'Upgrade complete.' in read('upgrade'))
 check('same version','The live version is not newer.' in read('same'))
 s=read('soak3')
 m=re.findall('KiB total=.*',s)
 check('memory',len(m)==2 and m[0]==m[1])
 check('boundary','RAMFS full.' in s and '32/32' in s and '0/32' in s and 'Input too long.' in s)
 print('cycles',s.count('RAW byte=0x5a'))
 k=read(fault,'kernel.log')
 check('exception','EXCEPTION vector=0x0000000000000006' in k and 'PANIC:' in k)

