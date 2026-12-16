---
type: definition
kind: object
summary: "An edge of a graph whose removal leaves the graph disconnected: the two sides then have no path between them that avoids the edge."
source: "[[digiovanni2024power]]"
locator: "Section 4.2"
review: draft
---

An edge $(v,u)$ of a finite undirected connected graph $G$ is a **cut-edge** (a bridge) when removing it from the edge set $E$ of $G$ leaves the remaining graph disconnected, so that every path from $v$ to $u$ in $G$ uses the edge $(v,u)$. For such an edge the [[commute time of a random walk]] between its endpoints is $2\lvert E \rvert$, twice the number of edges of $G$.

```quote
Since the commute time of two adjacent nodes $v,u$ equals $2\lvert\mathsf{E}\rvert$ if $(v,u)$ is a cut-edge (Aleliunas et al., 1979), our result shows that MPNNs may require $m=\Omega(\lvert\mathsf{E}\rvert)$ to generate enough mixing along a cut-edge, drawing a connection with Zhang et al. (2023), where it was shown that most GNNs fail to identify cut-edges on unattributed graphs.
```

## Remarks

The source uses the term at the end of Section 4.2 of [[digiovanni2024power]], after Theorem 4.4 and Corollary 4.5, where it is the case that makes the depth lower bound of Theorem 4.4 grow with the number of edges of the graph rather than with the distance between the two nodes: a cut-edge can join two nodes at distance one whose commute time is as large as $2\lvert E \rvert$. The definition is the graph-theoretic one; the source does not define it, and attributes the commute-time value to Aleliunas et al. (1979).