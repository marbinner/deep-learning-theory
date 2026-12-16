---
type: result
summary: "Transferring a label from a source to a target r hops away takes at least r message-passing iterations, yet an MPNN with a feature dimension independent of r solves it exactly, so the task has no bottleneck."
rigor: proved
kind: theorem
provenance: published
source: "[[mishayev2025short]]"
locator: "Theorem 1"
uses: ["[[Ring transfer task]]"]
independent-of: [target, initialization, algorithm]
shows: ["[[Oversquashing (definition)]]"]
architectures: ["[[Graph neural networks]]"]
about: ["[[Information flow across graph bottlenecks]]"]
review: draft
---

For any $r \ge 1$, consider the [[Ring transfer task]] on a graph $G$ in which a single source node $s$ and a single target node $z$ are at graph distance $r$: the source carries the identifier of the source and a label, and every other node carries the zero identifier and a label irrelevant to the problem. Any message-passing network that transfers the label of the source to the target node needs at least $r$ iterations, since before iteration $r$ the feature at $z$ depends only on nodes at distance less than $r$ from it. Yet there is a message-passing network with feature dimension independent of $r$ that solves the task exactly in $r$ iterations: it keeps a two-dimensional feature whose first entry is the maximum over the node and its neighbours of the first entry of the previous layer, and whose second entry is the maximum over the node and its neighbours of the product of the two entries, so that after $r$ iterations the target node holds the feature of the source. The statement holds with the ring topology replaced by any graph with the same distance, so the task needs depth but not capacity.

```quote
For any $r\geq 1$, the Ring Transfer task with radius $r$ requires at least $r$ iterations of an MPNN. However, there exists an MPNN that solves the task exactly whose node feature dimension is independent of $r$. This also holds if the ring topology is replaced with any other graph.
```

## Proof

The source proves it in Appendix A: the construction above is verified recursively on the iteration count $k$, showing that after $k$ iterations a node at distance at most $k$ from the source holds the source's feature and every other node has first entry zero; after $r$ iterations the target node holds the source's feature. For the lower bound the source gives no argument beyond that in fewer than $r$ iterations an MPNN cannot reach the target, which it calls clear, and its proof idea calls the necessity of $r$ iterations intuitive and well known.

## Remarks

The theorem bears on the conjecture of [[A topology-dependent distance threshold for message-passing networks]] without resolving it. The conjecture says that at a distance beyond a threshold no number of layers helps, for any bound on the width and on Lipschitz regularity, and it is stated for a given graph with a threshold that depends on that graph's topology. Here the result holds for every $r \ge 1$: the depth needed is $r$, and a feature dimension that does not depend on $r$ suffices, so at every radius a message-passing network solves the task; the obstruction the theorem rules out is the growth of the feature dimension with the radius that the source's canonical example, Tree Neighbors-Match, suffers from, where the root must hold information from an exponentially growing number of leaves. The source reads the same fact as evidence that the bottleneck and the vanishing gradient are two distinct mechanisms: on the ring task the accuracy and the gradient norm of a graph convolutional network both fall with the radius, which points to the vanishing-gradient mechanism rather than to the bottleneck. The source writes the number of iterations as `K` or `k` and the feature dimension as `d`; this note avoids naming the dimension. The source writes the target node as `t` and the radius as `r`; this note writes the target $z$ and the radius $r$ as declared in [[Ring transfer task]].