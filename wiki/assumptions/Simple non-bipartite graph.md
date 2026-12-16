---
type: assumption
axis: data
summary: "The graph on which the message-passing network operates is simple, undirected, connected and not bipartite."
source: "[[digiovanni2023oversquashing]]"
locator: "Appendix A"
review: draft
---

The graph $G$ of a [[Message-passing network with residual and aggregation weights|message-passing network with residual and aggregation weights]] is simple, undirected and connected, and is not bipartite. The source takes these as standing assumptions in Appendix A, so the largest eigenvalue of the normalized graph Laplacian is strictly less than two.

```quote
We take a graph $\mathsf{G}$ with nodes $\mathsf{V}$ and edges $\mathsf{E}\subset\mathsf{V}\times\mathsf{V}$, to be simple, undirected, and connected. [...] As common, from now on we assume that the graph is not bipartite, so that $\lambda_{n-1}<2$.
```

## Remarks

The source states the simplicity, undirectedness and connectedness of the graph at the start of Appendix A (line 966) and the non-bipartite condition in the spectral preliminaries (line 980). The latter keeps the largest eigenvalue of the normalized graph Laplacian strictly below two, which the proofs of the Section 5 bounds use for the geometric-series tail and positive definiteness of the message-passing matrix.
