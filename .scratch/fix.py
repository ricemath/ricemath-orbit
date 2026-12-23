import re,sys
for f in sys.argv[1:]:
    L=open(f).read().split('\n'); out=[]; i=0
    while i<len(L):
        if L[i].startswith('/// [`') and 'for a number' in L[i] or 'for number' in L[i] and L[i].endswith('uncertainty.'):
            j=i
            while L[j].startswith('///'): j+=1
            blk=L[i:j]
            m=re.match(r'pub fn (\w+)_u<',L[j])
            if m and not any('# Usage' in b for b in blk):
                n=m.group(1)
                k=blk.index('/// # Errors')
                blk[k:k]=['/// # Usage','///','/// Wrap each real input in `Measured`, in the order of [`%s`]. Use `Measured::exact` for an exact input.'%n,'///']
                blk+=['///','/// # See also','///','/// [`%s`] is the plain call; [`%s_propagate`] also gives the gradient.'%(n,n)]
            out+=blk; i=j; continue
        out.append(L[i]); i+=1
    open(f,'w').write('\n'.join(out))
