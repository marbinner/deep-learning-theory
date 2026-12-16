---
type: definition
kind: object
axis: [data, target]
summary: A task whose input is a permutation on the nodes of a graph, a start node and a path depth, and whose target is the node reached after that many successor steps.
source: "[[wu2026shared]]"
locator: "Section 3"
review: draft
---

The **graph walk task** takes a permutation $F_G$ on the nodes of a graph $G$, a starting node $s$ and a requested path depth $D$. The target is the node

$$F_G^{D}(s)$$

reached by applying the successor map $F_G$ $D$ times from $s$. The source's main models train on requested depths up to 8 and evaluate on ten-node cycles; intermediate readouts at loops before the final loop are not supervised.

```quote
Each input consists of a permutation $f_{G}$ on a graph $G$, a start node $s$, and a requested path depth $d=8$. Writing $f_{G}(v)$ for the successor of $v$, the target is $f_{G}^{8}(s)$.
```

> [!notation]
> - $G$ — the graph whose nodes are permuted.
> - $F_G$ — the successor permutation on the nodes of $G$.
> - $s$ — the start node.
> - $D$ — the requested path depth; the source writes `d=8`, while the wiki's $d$ is the input dimension.

## Remarks

- The source trains backbones on requested depths 1 to 8 (Appendix C.1); the quote gives the default depth 8 used in the main experiments.
- The target is a single node, not a path; the intermediate nodes $F_G^k(s)$ are known to the experimenter only for decoding readouts, not for training under the final-only arm.
