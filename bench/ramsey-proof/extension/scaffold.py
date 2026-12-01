"""Exact induced-scaffold search for a 37-vertex K4/J7 witness."""
import argparse
import itertools
import json
from fixed import check, extension_clauses, load, neighborhoods


def representatives(graph, count):
    # Use a rotation only after checking that it preserves the actual input graph.
    if graph['n'] != 36:
        raise ValueError('expected a 36-vertex Exoo scaffold')
    def rotate(i,k):
        return i // 18 * 18 + (i % 18 + k) % 18
    edges = set(map(tuple,graph['red_edges']))
    if {tuple(sorted((rotate(i,1),rotate(j,1)))) for i,j in edges} != edges:
        raise ValueError('rotation failed to preserve the input')
    for deleted in itertools.combinations(range(36),count):
        orbit = {tuple(sorted(rotate(i,k) for i in deleted)) for k in range(18)}
        if deleted == min(orbit):
            yield deleted,len(orbit)


def core(graph, deleted):
    mapping = {i:j for j,i in enumerate(i for i in range(graph['n']) if i not in deleted)}
    return {**graph, 'n':len(mapping), 'red_edges':[[mapping[i],mapping[j]] for i,j in graph['red_edges'] if i in mapping and j in mapping]}


def examine(graph, count):
    # Each new vertex must be a valid one-vertex extension of the unchanged core.
    stats={'search_nodes':0,'contradictory_leaves':0}
    pos,neg=extension_clauses(graph)
    opts=sorted(neighborhoods(pos,neg,graph['n'],stats))
    tested=0
    def add(partial, first, left):
        nonlocal tested
        if left==0:
            return partial
        n,k=partial['n'],graph['n']
        for ix in range(first,len(opts)):
            spokes=[[i,n] for i in range(k) if opts[ix] & (1<<i)]
            # Equal neighborhoods are allowed. Unlabeled new vertices can always be
            # ordered by their core neighborhoods, independent of their mutual edges.
            for bits in range(1<<(n-k)):
                extra=[[k+i,n] for i in range(n-k) if bits & (1<<i)]
                next_graph={**partial,'n':n+1,'red_edges':sorted(partial['red_edges']+spokes+extra)}
                tested+=1
                if n>k and not check(next_graph)['valid']:
                    continue
                sol=add(next_graph,ix,left-1)
                if sol is not None:
                    return sol
        return None
    witness=add(graph,0,count)
    return {'distinct_neighborhoods':len(opts),'tested_steps':tested,'witness':witness,**stats}


if __name__=='__main__':
    ap=argparse.ArgumentParser(description=__doc__);ap.add_argument('witness');ap.add_argument('--delete',type=int,choices=[1,2],required=True);args=ap.parse_args()
    graph=load(args.witness)
    if (graph['red_clique'],graph['blue_near_clique'])!=(4,7) or not check(graph)['valid']:
        ap.error('expected a valid K4/J7 witness')
    for deleted,size in representatives(graph,args.delete):
        row=examine(core(graph,deleted),args.delete+1)
        print(json.dumps({'deleted':deleted,'orbit_size':size,**row}),flush=True)
        if row['witness'] is not None:
            assert check(row['witness'])['valid']
            break
