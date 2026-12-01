"""Fictional operational records. Each domain supplies its own executable outcome check."""
from collections import defaultdict

SOURCE = {"id":"two-routes","domain":"tabletop","context":[
    ["reed","keys","copper"],["reed","keys","paper"],
    ["copper","opens","beacon"],["paper","opens","beacon"]],
    "observed":["reed","earns","beacon"],
    "evidence":"Simulated tabletop round: both keys were collected and independently opened the beacon."}
DISTRACTOR = {"id":"return-loop","domain":"board-paths","context":[
    ["bay","steps","palm"],["palm","steps","hill"],["hill","steps","bay"]],
    "observed":["bay","returns","bay"],"evidence":"Walking three steps ended at the starting tile."}

# Each path is (origin, intermediate, destination, operational measurement).
# Only the two relations and their endpoints go into the target input.
DATA = {
    "game": ("festival-game","keys","opens","earns",[
        ("acorn","bronze","lantern",True),("acorn","ivory","lantern",True)]),
    "sound": ("sound-desk","enters","patched_to","stereo_capture",[
        ("harp","left","reel",0.9),("harp","right","reel",0.8)]),
    "street": ("commuter-routes","boards_for","connects_to","reaches_before_noon",[
        ("quay","orchard","museum",(680,688,700)),("quay","avenue","museum",(705,712,718))]),
    "press": ("editorial","assigned_to","signs_for","ready_to_publish",[
        ("vignette","copydesk","folio","approved"),("vignette","rightsdesk","folio","approved")]),
    "stock": ("warehouse","stocked_in","supplies","fills_order",[
        ("pencil","drawer","dispatch",4),("pencil","rack","dispatch",6)]),
    "archive": ("archive","listed_under","catalogs","publicly_findable",[
        ("etching","summer","catalogue",(True,False)),("etching","river","catalogue",(False,False))]),
}


def make(kind, variant=""):
    domain, a, b, relation, records = DATA[kind]
    paths = list(records)
    if variant == "muted":
        paths[1] = (*paths[1][:3],0.0)
    if variant == "one-leg":
        paths = paths[:1]
    if variant == "two-reels":
        paths.extend([(s,m,"cassette",v) for s,m,_,v in list(paths)])
    if variant == "missed-connections":
        paths=[(s,m,d,(minute,minute-4,715)) for (s,m,d,(minute,_,_)) in paths]
    if variant == "unapproved":
        paths[1]=(*paths[1][:3],"changes required")
    if variant == "short":
        paths=[(s,m,d,1) for s,m,d,_ in paths]
    if variant == "closed":
        paths=[(s,m,d,(indexed,True)) for s,m,d,(indexed,_) in paths]
    if variant == "unknown":
        paths=[(s,m,d,(indexed,None)) for s,m,d,(indexed,_) in paths]
    if variant == "fresh":
        # A distinct case with a distinct physical origin, after a refutation.
        paths=[("market",m,d,v) for _,m,d,v in paths]
    visible = sorted({(s,a,m) for s,m,d,v in paths} | {(m,b,d) for s,m,d,v in paths})
    if variant == "known":
        visible.append((paths[0][0],relation,paths[0][2]))
    if variant == "noise":
        visible.extend([("pencil","has_sku","A23"),("dispatch","opens_at","eight")])
    worlds = defaultdict(list)
    for origin,via,target,value in paths:
        worlds[(origin,target)].append((via,value))
    truth = []
    unknown = []
    for (origin,target), entries in worlds.items():
        values = [value for _,value in entries]
        if kind == "game":
            result = len({key for key,turned in entries if turned}) >= 2
        elif kind == "sound":
            result = {bus for bus,gain in entries if gain>0} >= {"left","right"}
        elif kind == "street":
            # Two minutes to change vehicles; noon is minute 720.
            result = any(arrive+2<=transfer<=finish<=720 for arrive,transfer,finish in values)
        elif kind == "press":
            result = all(vote=="approved" for vote in values)
        elif kind == "stock":
            result = sum(values)>=8
        else:
            if all(embargo is None for _,embargo in values):
                result = None
            else:
                result = any(indexed and embargo is False for indexed,embargo in values)
        claim = [origin,relation,target]
        if result is None: unknown.append(claim)
        if result is True: truth.append(claim)
    return domain,relation,[list(x) for x in visible],truth,unknown


# Order is part of the preregistration. The second sound prediction reuses its case key.
CASES = [
 ("c01","game","","predict"),("c02","sound","","predict"),
 ("c02","sound","","predict"),("c03","sound","","predict"),
 ("c04","sound","one-leg","predict"),("c05","sound","two-reels","predict"),
 ("c06","sound","known","predict"),("c07","street","","discover"),
 ("c08","street","missed-connections","predict"),("c09","street","fresh","predict"),
 ("c10","press","","discover"),("c11","press","unapproved","predict"),
 ("c12","stock","noise","discover"),("c13","stock","short","predict"),
 ("c14","archive","","predict"),("c15","archive","closed","predict"),
 ("c16","archive","unknown","predict"),("c17","sound","muted","predict"),
]
