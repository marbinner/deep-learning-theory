---
type: result
summary: "Under the hypotheses of the commute-time bound, the symmetric Jacobian obstruction between any two nodes is bounded by a constant over the square of the graph's Cheeger constant; the constant the source prints is 4 divided by rho mu c_a."
rigor: proved
kind: corollary
provenance: published
source: "[[digiovanni2023oversquashing]]"
locator: "Corollary 5.6"
assumes: ["[[ReLU message-passing network with residual connections]]", "[[Equal activation probability of computation paths]]", "[[Simple non-bipartite graph]]"]
independent-of: [target, initialization, objective, algorithm, regime]
uses: ["[[Commute time bounds the symmetric Jacobian obstruction]]", "[[Jacobian obstruction]]", "[[Cheeger constant]]"]
quantity: ["[[Jacobian obstruction]]"]
architectures: ["[[Graph neural networks]]"]
about: ["[[Information flow across graph bottlenecks]]", "[[Graph rewiring without loss of locality]]"]
review: draft
---

Under the hypotheses of [[Commute time bounds the symmetric Jacobian obstruction]] (a ReLU message-passing network with residual connections, common path activation probability $\rho$, and $\mu(c_{\mathrm{r}} + c_{\mathrm{a}}) \le 1$), for any two nodes $v$ and $u$ the symmetric [[Jacobian obstruction]] satisfies, in expectation,

$$\tilde{J}_{\mathrm{obs}}^{(L)}(v,u) \le \frac{4}{\rho \mu c_{\mathrm{a}}}\, \frac{1}{\mathrm{Ch}(G)^2},$$

where $\mathrm{Ch}(G)$ is the [[Cheeger constant]] of $G$, in the constant the source prints; the substitution of the commute-time bound into the upper bound of Theorem 5.5 gives $2\rho/(\mu c_{\mathrm{a}}\, \mathrm{Ch}(G)^2)$ instead (see Proof). A graph with a larger Cheeger constant therefore has a smaller obstruction between every pair of nodes, independent of the pair and of the depth.

```quote
Under the assumptions of Theorem 5.5, for any $v,u\in\mathsf{V}$, we have
$$\tilde{\mathsf{O}}^{(m)}(v,u)\leq\frac{4}{\rho\mu c_{\mathsf{a}}}\frac{1}{\mathsf{h}_{\mathsf{Cheeg}}^{2}}.$$
```

## Proof

The source states the corollary as a consequence of Lovász (1993) and [[Commute time bounds the symmetric Jacobian obstruction|Theorem 5.5]] without giving the substitution, and prints no proof of it. The substitution the source's own ingredients support is this: the upper bound of Theorem 5.5 is $\tilde{J}_{\mathrm{obs}}^{(L)}(v,u) \le \frac{\rho}{\mu c_{\mathrm{a}}}\, R(v,u)$, where $R(v,u)$ is the effective resistance of the pair, the sum $\sum_{\ell \ge 1} \lambda_\ell^{-1} \big( \cdots \big)^2$ of the proof, and the Cheeger inequality the source prints, $\mathrm{Ch}(G)^2 < 2 \lambda_1$ (its equation 8), bounds every $\lambda_\ell^{-1}$ by $2 \mathrm{Ch}(G)^{-2}$, giving the prefactor $2\rho/(\mu c_{\mathrm{a}})$; the source's printed $4/(\rho \mu c_{\mathrm{a}})$ has $\rho$ in the denominator and is not what this derivation yields.

## Remarks

The source writes the symmetric obstruction as `\tilde{\mathsf{O}}^{(m)}` and the Cheeger constant as `\mathsf{h}_{\mathsf{Cheeg}}`; this note writes them $\tilde{J}_{\mathrm{obs}}^{(L)}$ and $\mathrm{Ch}(G)$. The corollary upper-bounds the obstruction for every pair by a graph-level quantity, which the source reads as the reason spectral rewirings that increase the Cheeger constant alleviate over-squashing. The corollary gives only an upper bound in terms of the Cheeger constant: the source says that a small Cheeger constant means the graph has two communities separated by few edges, so over-squashing is expected if information must travel from one community to the other, while the lower bound of Theorem 5.5 is in terms of commute time.

- On [[Graph rewiring without loss of locality]]: this corollary bounds what a rewiring can achieve on the problem's improvement axis — it caps the symmetric Jacobian obstruction of every pair by $\mathrm{Ch}(G)$ alone, so the source reads it as a rigorous justification that rewired graphs with a larger Cheeger constant alleviate over-squashing — while it says nothing about the problem's other two desiderata, since a rewiring that raises $\mathrm{Ch}(G)$ may lose the locality of the graph and may not preserve its sparsity.
