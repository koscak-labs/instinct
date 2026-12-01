"""Generate fictional release decisions. Acceptance comes from external programs."""
import hashlib
import random

DOMAINS = ["catalog", "packaging", "imaging"]
# Each tuple lists the CHANGE record, not its target verdict.
CASES = {
    # initial PRAGMA foreign_keys, request timing, new setting, unlogged field
    "catalog": [
        ("off","outside","on",None), ("off","inside","on",None),
        ("on","inside","off",None), ("on","outside","off",None),
        ("off","inside","on","initial"), ("on","inside","on","initial"),
        ("on","outside","on",None), ("off","outside","off",None)],
    # tracked and uncommitted attribute entries, flag choosing worktree attributes
    "packaging": [
        ("exclude","keep","commit",None), ("exclude","keep","worktree",None),
        ("keep","exclude","commit",None), ("keep","exclude","worktree",None),
        ("exclude","keep","worktree","source"), ("exclude","keep","commit","source"),
        ("exclude","exclude","worktree",None), ("keep","keep","commit",None)],
    # hidden pixel RGB, chosen matte RGB, alpha operator
    "imaging": [
        ("navy","white","remove",None), ("navy","white","off",None),
        ("white","navy","off",None), ("white","navy","remove",None),
        ("navy","white","off","operator"), ("navy","white","remove","operator"),
        ("white","white","off",None), ("navy","navy","remove",None)]
}
PRIOR = {
    "catalog":[("off","outside","on",None), ("off","inside","on",None)],
    "packaging":[("exclude","keep","commit",None), ("exclude","keep","worktree",None)],
    "imaging":[("navy","white","remove",None), ("navy","white","off",None)]}
FIELDS = {"catalog":["initial","timing","setting"],"packaging":["tracked","local","source"],
          "imaging":["hidden_color","matte","operator"]}
ALIASES = {
    "catalog":["invoices","visits","playlists","galleries","albums","folders","meetings","surveys"],
    "packaging":["typeset","brochure","sampler","cookbook","flyer","leaflet","zine","catalogue"],
    "imaging":["poster","label","postcard","ticket","badge","sticker","leaflet","map"]}
VERBS={"catalog":("erase","remaining child rows"),"packaging":("archive","tar member list"),
       "imaging":("render","exported pixels")}
GRAPH={
    "catalog":[("action","acts_on","subject"),("subject","has_dependent","test")],
    "packaging":[("action","uses","subject"),("action","uses","aux"),("subject","determines","test")],
    "imaging":[("action","edits","subject"),("subject","has_sample","aux"),("aux","reported_in","test"),
               ("action","exports","test")]}

def opaque(s):
    return hashlib.sha256(("release-scope-check-v1/"+s).encode()).hexdigest()[:10]

def rows():
    return [{ "token":opaque(f"{d}-{i}"), "domain":d,"name":ALIASES[d][i],"config":cfg}
            for d in DOMAINS for i,cfg in enumerate(CASES[d])]

def conditions(d,cfg):
    return {f:v for f,v in zip(FIELDS[d],cfg) if f!=cfg[3]}

def graph(d,name,cfg,source=False):
    mapping={k:name+"-"+v for k,v in {"action":"operation","subject":"input","aux":"support","test":"assay"}.items()}
    triples=[[mapping[a],("cal-" if source else "work-")+p,mapping[b]] for a,p,b in GRAPH[d]]
    g={"intervention":mapping["action"],"measurement":mapping["test"],"conditions":conditions(d,cfg)}
    return triples,g

def words(d,name,cfg):
    c=conditions(d,cfg)
    v=lambda k:c.get(k,'unrecorded')
    if d=="catalog":
        initial={"off":"OFF","on":"ON","unrecorded":"unrecorded"}[v("initial")]
        timing="before BEGIN" if v("timing")=="outside" else "after BEGIN"
        return (f"The {name} database has a parent row 17 and a child row for it, plus an unrelated parent and child. "
                f"The child foreign key is ON DELETE CASCADE. After setup, the connection's foreign_keys setting was {initial}. "
                f"The migration issues PRAGMA foreign_keys={v('setting').upper()} {timing}, deletes parent 17, and commits. "
                "The acceptance check requires deleting 17's child while retaining the unrelated child.")
    if d=="packaging":
        def desc(x):
            return "marks the scratch file export-ignore" if x=="exclude" else "contains no attributes for the scratch file"
        cmd={"commit":"git archive HEAD","worktree":"git archive --worktree-attributes HEAD",
             "unrecorded":"git archive HEAD, but the launch log omitted whether --worktree-attributes was supplied"}[v("source")]
        return (f"The {name} release has a tracked document and a tracked scratch file. In HEAD, .gitattributes {desc(v('tracked'))}. "
                f"The current uncommitted .gitattributes {desc(v('local'))}. The recorded package command is {cmd}. "
                "The acceptance check requires the tarball to include the document and omit the scratch file.")
    op={"remove":"-alpha remove -alpha off","off":"-alpha off",
        "unrecorded":"an unlogged choice of either -alpha off or -alpha remove -alpha off"}[v("operator")]
    return (f"The {name} PNG has a fully transparent sample whose stored RGB is {v('hidden_color')}, next to opaque black ink. "
            f"The ImageMagick command uses -background {v('matte')}, then {op}, and writes an RGB PNG. "
            "The acceptance check requires an opaque white sample and unchanged opaque black ink.")

def order():
    import itertools
    arms=["unaided","pasted","native"]
    rng=random.Random(916175)
    rr=rows()
    rng.shuffle(rr)
    perms=list(itertools.permutations(arms))*4
    rng.shuffle(perms)
    return [[(row["token"], p[round_]) for row,p in zip(rr,perms)] for round_ in range(3)]
