"""Re-run the archived help tests using just the new interactive expectation."""
from pathlib import Path
import sys
old, out = map(Path, sys.argv[1:])
source=(old / 'host.c').read_text()
before=r'"ok\n" LIST "1  echo ok\n"'
after=r'"ok\n" LIST "edit -   :p  :n  :i N  :r N  :d [N]  :clear  ::  :out  :q\n1  echo ok\n"'
assert source.count(before)==1
(out / 'host.c').write_text(source.replace(before, after))
(out / 'host.sh').write_bytes((old / 'host.sh').read_bytes())
