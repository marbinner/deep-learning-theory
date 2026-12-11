---
type: result
summary: "When the inverse temperature is at least a dimension-dependent constant times the square of the number of tokens, the tokens of the self-attention flow converge to a single point for almost every initial configuration."
rigor: proved
kind: theorem
provenance: published
source: "[[geshkovski2025mathematical]]"
locator: "Theorem 5.1"
assumes: ["[[Self-attention flow of tokens on the sphere]]", "[[Large inverse temperature]]", "[[Almost every initial token configuration]]", "[[Depth to infinity]]"]
shows: ["[[Token clustering]]"]
independent-of: [target, initialization, objective, algorithm]
architectures: ["[[Transformers]]"]
review: draft
---

For every $d, N \ge 2$, under [[large inverse temperature]] there is a set of initial configurations of full Lebesgue measure such that the tokens of the [[self-attention flow of tokens on the sphere]], and of its unnormalized variant, converge to a single point: for each such configuration there is $x^\star \in \mathbb{S}^{d-1}$ with

$$\lim_{t \to \infty} x_i(t) = x^\star$$

for all $i \in [N]$.

```quote
Fix $d,n\geq 2$. There exists a constant $C=C(d)>0$ depending only on $d$ such that whenever

$$\beta\geq Cn^{2},$$

the conclusion of Theorem 4.3 holds for both (SA) and (USA).
```

## Proof

In the source, Appendix B, by the same gradient-flow strategy as for [[Tokens cluster to one point for a small inverse temperature]]: the flow is a gradient flow of the interaction energy for a modified metric, the Łojasiewicz theorem gives convergence to a critical point, the center-stable manifold theorem makes strict saddle points non-generic, and the remaining step is that every local maximum of the energy is global.

## Remarks

- The bound grows with the number of tokens, so the condition becomes stronger as the sequence lengthens; the source notes that the two ranges of [[Small inverse temperature]] and large inverse temperature do not meet.
- The constant depends on the dimension and not on the number of tokens. The source's Figure 2 marks the proven ranges: this theorem covers large $\beta$ at every $d \ge 2$, and the dimension-dependent threshold of [[Tokens cluster at every inverse temperature in three or more dimensions]] covers every $\beta$ once $d \ge 3$.
