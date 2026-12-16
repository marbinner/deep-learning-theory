---
type: definition
kind: object
summary: The graph-level target that maps a graph to the reciprocal of the sum of reciprocal node degrees.
axis: target
source: "[[ko2021learning]]"
locator: "Section 4.2 and Appendix A.2, Eq. (7)"
review: draft
---

The **harmonic task** is the graph-level regression task whose target for a graph $G$ with node set $V$ is

$$f^\star(G)=\left(\sum_{v\in V}\left(\sum_{u\in N_G(v)}1\right)^{-1}\right)^{-1},$$

the reciprocal of the sum over nodes of the reciprocal node degree, equivalently the harmonic mean degree divided by the number of nodes.

> [!notation]
> - $G$ — the input graph, with node set $V$ and neighbor sets $N_G(v)$.
> - $V$ — the set of nodes of $G$.
> - $v$, $u$ — nodes of $G$.
> - $N_G(v)$ — the set of nodes adjacent to $v$ in $G$; the source writes `N(v)`.

```quote
We analyze the extrapolation ability of GNNs on the harmonic task, whose exact functional form is given as

$\displaystyle f^{\star}(G)=\Bigg(\sum_{v\in V}\bigg(\sum_{u\in N(v)}1\bigg)^{-1}\Bigg)^{-1}.$

(7)
```

## Remarks

- The source describes the task in words as "the harmonic mean node degree divided by the number of nodes" (Section 4.2); the formula above is its exact form in Appendix A.2.
- The target is the graph-level task for which [[ko2021learning]] also prove the one-layer GNP theorem and its negative counterpart for basic pooling.
