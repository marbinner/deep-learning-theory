---
type: result
summary: "Under the hypotheses of the commute-time bound, the symmetric Jacobian obstruction between any two nodes is at most four divided by rho mu c_a times the inverse square of the graph's Cheeger constant."
rigor: proved
kind: corollary
provenance: published
source: "[[digiovanni2023oversquashing]]"
locator: "Corollary 5.6"
assumes: ["[[ReLU message-passing network with residual connections]]", "[[Equal activation probability of computation paths]]", "[[Simple non-bipartite graph]]", "[[Residual weight at least aggregation weight]]"]
independent-of: [target, initialization, objective, algorithm, regime]
uses: ["[[Commute time bounds the symmetric Jacobian obstruction]]", "[[Jacobian obstruction]]", "[[Cheeger constant]]"]
quantity: ["[[Jacobian obstruction]]"]
architectures: ["[[Graph neural networks]]"]
about: ["[[Information flow across graph bottlenecks]]"]
review: draft
---

Under the hypotheses of [[Commute time bounds the symmetric Jacobian obstruction]] (a ReLU message-passing network with residual connections, common path activation probability $\rho$, and $\mu(c_{\mathrm{r}} + c_{\mathrm{a}}) \le 1$), for any two nodes $v$ and $u$ the symmetric [[Jacobian obstruction]] satisfies, in expectation,

$$\tilde{J}_{\mathrm{obs}}^{(L)}(v,u) \le \frac{4}{\rho \mu c_{\mathrm{a}}}\, \frac{1}{\mathrm{Ch}(G)^2},$$

where $\mathrm{Ch}(G)$ is the [[Cheeger constant]] of $G$. A graph with a larger Cheeger constant therefore has a smaller obstruction between every pair of nodes, independent of the pair and of the depth.

```quote
Under the assumptions of Theorem 5.5, for any $v,u\in\mathsf{V}$, we have
$$\tilde{\mathsf{O}}^{(m)}(v,u)\leq\frac{4}{\rho\mu c_{\mathsf{a}}}\frac{1}{\mathsf{h}_{\mathsf{Cheeg}}^{2}}.$$
```

## Proof

The source states the corollary as a consequence of Lovász (1993) and [[Commute time bounds the symmetric Jacobian obstruction|Theorem 5.5]] without giving the substitution; substituting the commute-time bound into the upper bound of Theorem 5.5 gives the prefactor $4\rho/(\mu c_{\mathrm{a}})$, whereas the source prints $4/(\rho\mu c_{\mathrm{a}})$.

## Remarks

The source writes the symmetric obstruction as `\tilde{\mathsf{O}}^{(m)}` and the Cheeger constant as `\mathsf{h}_{\mathsf{Cheeg}}`; this note writes them $\tilde{J}_{\mathrm{obs}}^{(L)}$ and $\mathrm{Ch}(G)$. The corollary upper-bounds the obstruction for every pair by a graph-level quantity, which the source reads as the reason spectral rewirings that increase the Cheeger constant alleviate over-squashing. The corollary gives only an upper bound in terms of the Cheeger constant: the source says that a small Cheeger constant means the graph has two communities separated by few edges, so over-squashing is expected if information must travel from one community to the other, while the lower bound of Theorem 5.5 is in terms of commute time.
