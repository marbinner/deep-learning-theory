---
type: result
summary: "A ReLU message-passing network with common path activation and mu (c_r + c_a) <= 1 has symmetric Jacobian obstruction proportional to commute time over 2|E|, up to node-independent constants and an exponentially small depth error."
rigor: proved
kind: theorem
provenance: published
source: "[[digiovanni2023oversquashing]]"
locator: "Theorem 5.5"
assumes: ["[[ReLU message-passing network with residual connections]]", "[[Equal activation probability of computation paths]]", "[[Simple non-bipartite graph]]"]
independent-of: [target, initialization, objective, algorithm, regime]
uses: ["[[Jacobian obstruction]]", "[[Commute time of a random walk]]"]
quantity: ["[[Jacobian obstruction]]"]
architectures: ["[[Graph neural networks]]"]
about: ["[[Information flow across graph bottlenecks]]", "[[Graph rewiring without loss of locality]]"]
review: draft
---

Let a [[ReLU message-passing network with residual connections|ReLU message-passing network with residual connections]] have depth $L$, width $m$, weight matrices with maximal spectral norm $\mu$ and smallest singular value $\nu$, on a [[Simple non-bipartite graph|simple non-bipartite graph]], and assume that all computation paths are activated with common probability $\rho$ ([[Equal activation probability of computation paths]]). If $\mu (c_{\mathrm{r}} + c_{\mathrm{a}}) \le 1$, then there exists a constant $\varepsilon_G > 0$, independent of the nodes $v$ and $u$, such that in expectation over the activation paths,

$$\varepsilon_G \big(1 - o(L)\big)\, \frac{\rho}{\nu c_{\mathrm{a}}}\, \frac{\tau(v,u)}{2 \lvert E \rvert} \le \tilde{J}_{\mathrm{obs}}^{(L)}(v,u) \le \frac{\rho}{\mu c_{\mathrm{a}}}\, \frac{\tau(v,u)}{2 \lvert E \rvert},$$

where $\tau(v,u)$ is the [[Commute time of a random walk|commute time]] between $v$ and $u$, $\lvert E \rvert$ is the number of edges, and $o(L) \to 0$ exponentially fast as $L$ grows. Thus nodes with small commute time exchange information better in the network, and nodes with large commute time have a large symmetric [[Jacobian obstruction]], independently of the depth up to the decaying error term.

> [!notation]
> - $\mu$ — the maximal spectral norm of the weight matrices; the source writes it `\mu`.
> - $\nu$ — the minimal singular value across the weight matrices; the source writes it `\nu`.
> - $\varepsilon_G$ — a positive constant depending on $G$ and independent of the nodes $v$ and $u$; the source writes it `\epsilon_{\mathsf{G}}`.
> - $\tau(v,u)$ — the commute time between $v$ and $u$.

```quote
Consider an $\mathsf{MPNN}$ as in Eq. (7) with $\mu$ the maximal spectral norm of the weight matrices and $\nu$ the minimal singular value. Let Assumption 5.1 hold.
If $\mu(c_{\mathsf{r}}+c_{\mathsf{a}})\leq 1$, then there exists $\epsilon_{\mathsf{G}}$, independent of nodes $v,u$, such that in expectation, we have
$\displaystyle\epsilon_{\mathsf{G}}(1-o(m))\frac{\rho}{\nu c_{\mathsf{a}}}\frac{\tau(v,u)}{2\lvert\mathsf{E}\rvert}\leq\tilde{\mathsf{O}}^{(m)}(v,u)\leq\frac{\rho}{\mu c_{\mathsf{a}}}\frac{\tau(v,u)}{2\lvert\mathsf{E}\rvert},$
with $o(m)\rightarrow 0$ exponentially fast with $m$ increasing.
```

## Proof

The source proves the theorem in Appendix D by diagonalizing the message-passing matrix in the Laplacian eigenbasis, summing the resulting geometric series, and identifying the remaining spectral sum with the effective resistance and hence with the commute time through the identity that twice the effective resistance times the number of edges equals the commute time; the tail decays exponentially in depth. The proof uses the non-bipartite graph assumption and, "by assumption", $c_{\mathrm{r}} \ge c_{\mathrm{a}}$ ([[Residual weight at least aggregation weight]]) to make the message-passing matrix positive definite; the theorem statement itself does not list this inequality among its hypotheses.

## Remarks

The source writes the depth as `m` and the symmetric obstruction as `\tilde{\mathsf{O}}^{(m)}`; this note writes $L$ and $\tilde{J}_{\mathrm{obs}}^{(L)}$. The theorem holds in expectation over activation patterns, and the bounds are independent of the depth up to the exponentially small error. The width $m$ does not appear explicitly; the weights enter through $\mu$ and $\nu$, and the graph enters through the commute time $\tau(v,u)$ divided by $2 \lvert E \rvert$, which is the effective resistance of the pair.

- On [[Graph rewiring without loss of locality]]: this theorem names the quantity that bounds the improvement direction of the problem — the symmetric Jacobian obstruction between any two nodes sits between two constants times $\tau(v,u)$ over $2 \lvert E \rvert$ — and the source reads it as an obstruction independent of the depth that rewirings lowering the commute time reduce, which is the reduction of over-squashing the problem's first desideratum asks of the added edges; what the theorem says nothing about is whether those added edges preserve the graph's locality or its sparsity.
