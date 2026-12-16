---
type: result
summary: "In a ReLU message-passing network with common path activation and nu (c_r + c_a) = 1, the Jacobian obstruction is at least a positive constant times access time over twice the edge count, up to an exponentially small depth error."
rigor: proved
kind: theorem
provenance: published
source: "[[digiovanni2023oversquashing]]"
locator: "Theorem 5.3"
assumes: ["[[ReLU message-passing network with residual connections]]", "[[Equal activation probability of computation paths]]", "[[Simple non-bipartite graph]]"]
independent-of: [target, initialization, objective, algorithm, regime]
uses: ["[[Jacobian obstruction]]", "[[Access time of a random walk]]"]
quantity: ["[[Jacobian obstruction]]"]
architectures: ["[[Graph neural networks]]"]
about: ["[[Information flow across graph bottlenecks]]"]
review: draft
---

Let a [[ReLU message-passing network with residual connections|ReLU message-passing network with residual connections]] have depth $L$, width $m$ and weight matrices whose smallest singular value across all layers is $\nu > 0$, on a [[Simple non-bipartite graph|simple non-bipartite graph]], and assume that all computation paths are activated with common probability $\rho$ ([[Equal activation probability of computation paths]]). If $c_{\mathrm{r}}$ and $c_{\mathrm{a}}$ satisfy $\nu (c_{\mathrm{r}} + c_{\mathrm{a}}) = 1$, then in expectation over the activation paths, for any two nodes $v$ and $u$,

$$J_{\mathrm{obs}}^{(L)}(v,u) \ge \frac{\rho}{\nu c_{\mathrm{a}}}\, \frac{T(u,v)}{2 \lvert E \rvert} + o(L),$$

where $T(u,v)$ is the [[Access time of a random walk|access time]] from $u$ to $v$, $\lvert E \rvert$ is the number of edges, and $o(L) \to 0$ exponentially fast as the depth $L$ grows. Thus high access time from the source node to the target node forces a high [[Jacobian obstruction]], independent of the depth up to the exponentially small term.

> [!notation]
> - $\nu$ — the smallest singular value across all weight matrices; the source writes it `\nu`.
> - $T(u,v)$ — the access time from node $u$ to node $v$; the source writes it `\mathsf{t}(u,v)`.

```quote
Consider an $\mathsf{MPNN}$ as in Eq. (7) and let Assumption 5.1 hold. If $\nu$ is the smallest singular value across all weight matrices and $c_{\mathsf{r}},c_{\mathsf{a}}$ are such that $\nu(c_{\mathsf{r}}+c_{\mathsf{a}})=1$, then, in expectation, we have
$$\mathsf{O}^{(m)}(v,u)\geq\frac{\rho}{\nu c_{\mathsf{a}}}\frac{\mathsf{t}(u,v)}{2\lvert\mathsf{E}\rvert}+o(m),$$
with $o(m)\rightarrow 0$ exponentially fast with $m$.
```

## Proof

The source proves the theorem in Appendix D. It writes the expected contrast using Assumption 5.1, diagonalizes the message-passing matrix in the Laplacian eigenbasis, sums the resulting geometric series using $\nu(c_{\mathrm{r}} + c_{\mathrm{a}}) = 1$, and applies Lovász's spectral identity (Lovász 1993, Theorem 3.1) to identify the leading term with the access time divided by $2 \lvert E \rvert$; the error term is the exponentially decaying geometric-series tail, whose decay uses the non-bipartite graph assumption.

## Remarks

The source writes the depth as `m` and the Jacobian obstruction as `\mathsf{O}^{(m)}`; this note writes them $L$ and $J_{\mathrm{obs}}^{(L)}$. The bound holds in expectation over the activation patterns and is asymptotic in depth: the leading term does not depend on depth, which is why the source says high access-time obstruction cannot be removed just by increasing the number of layers. The width enters the condition only through the singular values of the weight matrices, not explicitly in the right-hand side.
