---
type: result
summary: "In three or more dimensions the tokens of the self-attention flow converge to a single point for almost every initial configuration, at every inverse temperature."
rigor: proved
kind: theorem
provenance: published
source: "[[geshkovski2025mathematical]]"
locator: "Theorem 6.1"
assumes: ["[[Self-attention flow of tokens on the sphere]]", "[[At least three dimensions]]", "[[Almost every initial token configuration]]", "[[Depth to infinity]]"]
shows: ["[[Token clustering]]"]
independent-of: [target, initialization, objective, algorithm]
architectures: ["[[Transformers]]"]
review: draft
---

Let $N \ge 2$ and suppose there are [[at least three dimensions]]. Then at every inverse temperature $\beta \ge 0$, for Lebesgue almost every initial configuration, the tokens of the [[self-attention flow of tokens on the sphere]], and of its unnormalized variant, converge to a single point: there is $x^\star \in \mathbb{S}^{d-1}$ with

$$\lim_{t \to \infty} x_i(t) = x^\star$$

for all $i \in [N]$. No bound on the inverse temperature is needed.

```quote
Fix $n\geq 2$, $d\geq 3$ and $\beta\geq 0$. Then the conclusion of Theorem 4.3 holds for both (SA) and (USA).
```

## Proof

The source recalls this as Theorem 6.1 and attributes it to earlier work; it does not prove it. Its Section 6 explains the mechanism: in $d > 2$ there is a continuum of directions in which all tokens can be moved at once, and since there are finitely many tokens one can find a direction that brings all of them closer, whereas in $d = 2$ the natural perturbations have to select which tokens move.

## Remarks

- The statement is the one place where the source's clustering results do not need a bound on the inverse temperature, and the source says that the restrictions on $\beta$ in [[Tokens cluster to one point for a small inverse temperature]] and [[Tokens cluster to one point for a large inverse temperature]] are specific to the two-dimensional case.
- The source's Remark 6.2 draws a consequence: whenever the conclusion holds, neither flow has a smooth invariant measure. That consequence is not part of this statement.
