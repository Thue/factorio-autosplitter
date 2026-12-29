# minimal PDB reader. Usage: pdb.py syms PDB OUT | pdb.py lay PDB Class... | pdb.py enum PDB regex
import struct,sys,re
class P:
    def __init__(s,fn):
        f=s.f=open(fn,'rb').read(); u=lambda o:struct.unpack_from('<I',f,o)[0]; bs=s.bs=u(32); dsz=u(44); nb=lambda n:(n+bs-1)//bs
        d=b''.join(f[b*bs:b*bs+bs] for b in struct.unpack_from('<%dI'%nb(dsz),f,u(52)*bs))[:dsz]
        n=struct.unpack_from('<I',d)[0]; s.sz=struct.unpack_from('<%dI'%n,d,4); o=4+4*n; s.st=[]
        for z in s.sz: k=0 if z==0xffffffff else nb(z); s.st.append(struct.unpack_from('<%dI'%k,d,o)); o+=4*k
    def s(s,i): return b''.join(s.f[b*s.bs:b*s.bs+s.bs] for b in s.st[i])[:s.sz[i]]
    def syms(s):
        d=s.s(3); symrec=struct.unpack_from('<H',d,20)[0]; subs=struct.unpack_from('<iiiii',d,24); o=64+sum(subs)+struct.unpack_from('<i',d,48+4)[0]*0
        mod,sc,smap,src,ts,mfc,dbg,ec=struct.unpack_from('<iiiiIiii',d,24); q=64+mod+sc+smap+src+ts+ec
        sect=struct.unpack_from('<11H',d,q)[5]; h=s.s(sect); va=[0]+[struct.unpack_from('<I',h,i*40+12)[0] for i in range(len(h)//40)]
        r=s.s(symrec); p=0; out=[]
        while p<len(r):
            l,k=struct.unpack_from('<HH',r,p)
            if k==0x110e:
                fl,off,sg=struct.unpack_from('<IIH',r,p+4)
                if 0<sg<len(va): out.append((va[sg]+off,r[p+14:r.index(b'\0',p+14)].decode('latin1')))
            p+=l+2
        return sorted(out)
    def types(s):
        t=s.t=s.s(2); _,hs,s.lo,_,rb=struct.unpack_from('<5I',t); p=hs; s.R=[]; s.C={}; s.E={}
        while p<hs+rb:
            l,k=struct.unpack_from('<HH',t,p); s.R.append(p)
            if k in(0x1504,0x1505) and not t[p+6]&0x80: z,q=s.num(p+20); s.C[s.z(q)[0]]=(z,s.u(p+8))
            if k==0x1507 and not t[p+6]&0x80: s.E[s.z(p+16)[0]]=s.u(p+12)
            p+=l+2
        return s
    def u(s,o): return struct.unpack_from('<I',s.t,o)[0]
    def num(s,o):
        v=struct.unpack_from('<H',s.t,o)[0]
        if v<0x8000: return v,o+2
        a,b={0x8000:('b',1),0x8001:('h',2),0x8002:('H',2),0x8003:('i',4),0x8004:('I',4),0x8009:('q',8),0x800a:('Q',8)}[v]
        return struct.unpack_from('<'+a,s.t,o+2)[0],o+2+b
    def z(s,o): e=s.t.index(b'\0',o); return s.t[o:e].decode('latin1'),e+1
    def tn(s,i,d=0):
        if i<s.lo: return 'T%x'%i
        p=s.R[i-s.lo]; k=struct.unpack_from('<H',s.t,p+2)[0]
        if k in(0x1504,0x1505): return s.z(s.num(p+20)[1])[0]
        if k==0x1002: return s.tn(s.u(p+4),d+1)+'*' if d<6 else '*'
        if k==0x1001: return s.tn(s.u(p+4),d+1)
        if k==0x1507: return s.z(p+16)[0]
        return 'L%x'%k
    def fields(s,fl):
        out=[]; t=s.t
        if fl<s.lo: return out
        p=s.R[fl-s.lo]; e=p+2+struct.unpack_from('<H',t,p)[0]; p+=4
        while p<e:
            if t[p]>=0xf0: p+=t[p]&15; continue
            k=struct.unpack_from('<H',t,p)[0]
            if k==0x150d: o,q=s.num(p+8); n,p2=s.z(q); out.append((o,n,s.tn(s.u(p+4)))); p=p2
            elif k==0x1400: o,q=s.num(p+8); out.append((o,'<base>',s.tn(s.u(p+4)))); p=q
            elif k in(0x1401,0x1402): p=s.num(s.num(p+12)[1])[1]
            elif k in(0x150e,0x1510,0x150f): p=s.z(p+8)[1]
            elif k==0x1511: a=struct.unpack_from('<H',t,p+2)[0]; p=s.z(p+8+(4 if (a>>2)&7 in(4,6) else 0))[1]
            elif k==0x1409: p+=8
            elif k==0x1502: v,q=s.num(p+4); n,p=s.z(q); out.append((v,n,'='))
            elif k==0x1404: out+=s.fields(s.u(p+4)); p+=8
            else: out.append((-1,'?%x'%k,'')); break
        return out
if __name__=='__main__':
    a=sys.argv; p=P(a[2])
    if a[1]=='syms': open(a[3],'w').writelines('%08x %s\n'%x for x in p.syms())
    elif a[1]=='enum':
        p.types()
        for n,f in p.E.items():
            if re.search(a[3],n): print(n,' '.join('%s=%d'%(m,v) for v,m,_ in p.fields(f)))
    else:
        p.types()
        for n in a[3:]:
            if n not in p.C: print('??',n); continue
            print('== %s size 0x%x'%(n,p.C[n][0]))
            for o,m,ty in p.fields(p.C[n][1]): print('  %5x %-36s %s'%(o,m,ty[:80]))
