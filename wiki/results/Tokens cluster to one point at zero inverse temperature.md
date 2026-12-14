---
type: result
summary: "At inverse temperature zero, for almost every initial configuration the tokens of the self-attention flow converge to a single point of the sphere."
rigor: proved
kind: theorem
provenance: published
source: "[[geshkovski2025mathematical]]"
locator: "Theorem 4.1"
assumes: ["[[Self-attention flow of tokens on the sphere]]", "[[Zero inverse temperature]]", "[[Almost every initial token configuration]]"]
shows: ["[[Token clustering]]"]
independent-of: [target, initialization, objective, algorithm]
architectures: ["[[Transformers]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

For every $d, N \ge 2$, at [[zero inverse temperature]], for Lebesgue almost every initial configuration, the tokens of the [[self-attention flow of tokens on the sphere]] converge to a single point: there is $x^\star \in \mathbb{S}^{d-1}$ such that

$$\lim_{t \to \infty} x_i(t) = x^\star$$

for every $i \in [N]$.

```quote
Let $d,n\geq 2$. For Lebesgue almost any initial sequence $(x_{i}(0))_{i\in[n]}\in(\mathbb{S}^{d-1})^{n}$, there exists some point $x^{*}\in\mathbb{S}^{d-1}$ such that the unique solution $(x_{i}(\cdot))_{i\in[n]}\in C^{0}(\mathbb{R}_{\geq 0};(\mathbb{S}^{d-1})^{n})$ to the corresponding Cauchy problem for (4.1) satisfies

$$\lim_{t\to+\infty}x_{i}(t)=x^{*}$$

for any $i\in[n]$.
```

## Proof

In the source, Appendix A, by reading the flow at zero inverse temperature as the gradient flow of the interaction energy on $(\mathbb{S}^{d-1})^N$ and applying the Łojasiewicz theorem, with a lemma on the center-stable manifold that makes convergence to a saddle point non-generic. The source notes that the same flow was known to converge to an antipodal configuration, with one token at $-x^\star$, and that the contribution of the theorem is that this is non-generic.

## Remarks

- The theorem is stated for Eq. (4.1) of the source, which is both the normalized and the unnormalized flow at zero inverse temperature, so it holds for both flows of the definition.
- The conclusion is convergence, without a rate. The source proves the rate separately in the high-dimensional case, where it is exponential ([[Tokens cluster at an exponential rate when there are at least as many dimensions as tokens]]).
