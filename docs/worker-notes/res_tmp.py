import re,sys
for f in sys.argv[1:]:
    s=open(f).read()
    m=re.search(r'<<<<<<< HEAD\n(.*?)=======\n(.*?)>>>>>>> [^\n]*\n',s,re.S)
    ours,theirs=m.group(1),m.group(2)
    if f.endswith('.py'):
        new='PAGES = ("README.md", "python/README.md", "wasm/js/README.md", "go/README.md", "fortran/README.md", "cobol/README.md")\n'
    else:
        fo=re.search(r'\[Fortran\]\([^)]*\)',ours).group(0)
        new=re.sub(r'\[Fortran \(under construction\)\]\([^)]*\)',lambda _:fo,theirs)
        if not (new!=theirs and ours.count('\n')==1 and theirs.count('\n')==1):
            print("CHECK",f); continue
    open(f,'w').write(s[:m.start()]+new+s[m.end():])
