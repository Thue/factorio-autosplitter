# Run by test.sh with versions that are laid out differently: the auto splitter must say so, and do nothing.
menu(); generator(); click(819, 139); time.sleep(.3); expect('nothing happens at the dice', wait=.5)
said_so = [l.split(None, 1)[1].strip() for l in open(W + '/host.txt') if 'not supported' in l and 'status:' in l]
# twice if another game is open, which cannot be used either
print('ok  ' if 1 <= len(said_so) <= 2 else 'FAIL', 'says that the version is not supported:', said_so)
