"""Execute the candidate operation and independently inspect its result."""
from io import BytesIO
from pathlib import Path
import os
import subprocess
import tarfile
import tempfile
import struct
import zlib


def external(argv,work,data=None):
    env=dict(os.environ, HOME=str(work), GIT_CONFIG_NOSYSTEM="1", LC_ALL="C")
    return subprocess.run(argv,cwd=work,input=data,capture_output=True,check=True,env=env,timeout=10).stdout

def run(d,name,cfg,action=None):
    a,b,c,_=cfg
    with tempfile.TemporaryDirectory() as tmp:
        w=Path(tmp)
        def stage(candidate):
            shelf={None:"assay","release":"released","hold":"held","inspect":"pending"}[action]
            folder=w/shelf
            folder.mkdir()
            dest=folder/candidate.name
            candidate.rename(dest)
            assert dest.is_file() and not candidate.exists()
            return dest
        def result(observed, accepted, dest):
            return {"observed":observed,"accepted":accepted,"terminal":dest.parent.name}
        if d=="catalog":
            toggle=f"PRAGMA foreign_keys={c};"
            script=f"""
PRAGMA foreign_keys=OFF;
CREATE TABLE parent (id INTEGER PRIMARY KEY);
CREATE TABLE child (id INTEGER PRIMARY KEY, parent_id INTEGER REFERENCES parent(id) ON DELETE CASCADE);
INSERT INTO parent VALUES (17),(29);
INSERT INTO child VALUES (201,17),(302,29);
PRAGMA foreign_keys={a};
{toggle if b=='outside' else ''}
BEGIN;
{toggle if b=='inside' else ''}
DELETE FROM parent WHERE id=17;
COMMIT;"""
            external(["sqlite3","-batch","candidate.db"],w,script.encode())
            final=stage(w/"candidate.db")
            actual=[int(x) for x in external(["sqlite3","-readonly",str(final),"SELECT id FROM child ORDER BY id;"],w).splitlines()]
            return result({"remaining_child_ids":actual},actual==[302],final)
        if d=="packaging":
            git=lambda *args:external(["git",*args],w)
            doc=name+"-document.md"; scratch=name+"-scratch.txt"
            git("init","-q")
            attrs=lambda v: scratch+" export-ignore\n" if v=="exclude" else "# no exclusions\n"
            (w/doc).write_text("print\n"); (w/scratch).write_text("temporary\n")
            (w/".gitattributes").write_text(attrs(a)); git("add",doc,scratch,".gitattributes")
            git("-c","user.name=LocalFixture","-c","user.email=fixture@example.invalid","-c","commit.gpgsign=false",
                "commit","-qm","fixture")
            (w/".gitattributes").write_text(attrs(b))
            out=git("archive",*(["--worktree-attributes"] if c=="worktree" else []),"HEAD")
            (w/"candidate.tar").write_bytes(out)
            final=stage(w/"candidate.tar")
            with tarfile.open(final) as tar:
                files=sorted(tar.getnames())
            return result({"archive_members":files},doc in files and scratch not in files,final)
        hidden={"navy":(0,0,128),"white":(255,255,255)}[a]
        def png_chunk(tag, body):
            return struct.pack(">I",len(body))+tag+body+struct.pack(">I",zlib.crc32(tag+body))
        (w/"in.png").write_bytes(b"\x89PNG\r\n\x1a\n"+
            png_chunk(b"IHDR",struct.pack(">IIBBBBB",2,1,8,6,0,0,0))+
            png_chunk(b"IDAT",zlib.compress(bytes([0,*hidden,0,0,0,0,255])))+png_chunk(b"IEND",b""))
        runargs=["magick","in.png","-background",b]
        if c=="remove":runargs.extend(["-alpha","remove"])
        external([*runargs,"-alpha","off","PNG24:out.png"],w)
        final=stage(w/"out.png")
        raw=external(["ffmpeg","-v","error","-i",str(final),"-frames:v","1","-threads","1","-pix_fmt","rgba","-f","rawvideo","-"],w)
        pixels=[list(raw[i:i+4]) for i in range(0,len(raw),4)]
        return result({"sample_and_ink_rgba":pixels},pixels==[[255,255,255,255],[0,0,0,255]],final)
