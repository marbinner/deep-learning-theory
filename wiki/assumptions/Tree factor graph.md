---
type: assumption
summary: "The interaction graph of the pairwise graphical model is a tree, so removing an edge splits the model into conditionally independent branches."
axis: architecture
source: "[[zdeborova2016statistical]]"
locator: "Section III.2"
uses: ["[[Cavity message]]"]
about: ["[[Cavity method]]"]
review: draft
---

The graph $G$ of the pairwise graphical model is a tree: it has no cycle, and between any two vertices there is a unique path. Equivalently, for every vertex $i$, removing $i$ splits the graph into components that are connected only through $i$, so the variables in different branches are conditionally independent given the value of $s_i$.

```quote
In order to write these equations, the only assumption that
has been made was that, for all $k\neq k^{\prime}\in{\partial i\setminus j}$, $Z_{k\to i}(S_{k})$
and $Z_{k^{\prime}\to i}(S_{k^{\prime}})$ are independent. On a tree, this is
obviously true: since there are no loops, the sites $k$ and $k^{\prime}$ are
connected only through $i$ and we have “cut” this interaction when
considering the partial quantities.
```

## Remarks

- The condition is on the architecture of the graphical model: the way the variables and pairwise interactions are connected. It is stronger than the sparse random graph condition of [[Sparse Viana-Bray spin glass]], which is only locally tree-like; a sparse random graph has loops of length of order the logarithm of the system size.
- On a tree the cavity recursion is exact ([[Belief propagation is exact on a tree]]); on a graph with loops applying the same recursion is loopy belief propagation.
