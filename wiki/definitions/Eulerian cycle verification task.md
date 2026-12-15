---
type: definition
kind: object
axis: [data, target]
summary: The task of deciding whether a given list of path fragments can be ordered into an Eulerian cycle using each edge of the graph once.
source: "[[yehudai2025depth]]"
locator: "Section 5.1 and Appendix C.2"
review: draft
---

In the **Eulerian cycle verification task**, the input is a directed multigraph together with a list of path fragments, each fragment being a pair of consecutive edges, and the target is whether the fragments can be ordered so that they form a single Eulerian cycle that uses every edge of the graph exactly once. The source writes the graph's number of nodes as `n` and the number of edges as `N`; this note writes them $N_{\mathrm{v}}$ and $N_{\mathrm{e}}$ when they are needed.

```quote
Given a graph and a list of ‘‘path fragments,’’ where each fragment consists of a pair of subsequent edges in a path, the goal of the Eulerian cycle verification problem is to determine whether the properly ordered fragments comprise an Eulerian
[...]
We establish the hardness of this problem on multi-graphs under the well-accepted “$1$ vs. $2$ cycle” conjecture.
```

> [!notation]
> - $N_{\mathrm{v}}$ — the number of nodes of the multigraph; the source writes it `n`.
> - $N_{\mathrm{e}}$ — the number of edges of the multigraph; the source writes it `N`.

## Remarks

- Appendix C.2 gives the formal version: every edge of the graph appears in exactly two pairs of the fragmented path, and there is a permutation of the pairs in which each pair's second edge is the first edge of the next pair (properties 1 and 2 of Appendix C.2).
- The source treats Eulerian cycle detection as a sequential task on adjacency-node tokenization inputs (Appendix C.2).
