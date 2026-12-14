---
type: result
summary: "In three or more dimensions the tokens of the self-attention flow converge to a single point for almost every initial configuration, at every inverse temperature; the source recalls this theorem of earlier work and does not prove it."
rigor: proved
kind: theorem
provenance: published
source: "[[geshkovski2025mathematical]]"
locator: "Theorem 6.1"
assumes: ["[[Self-attention flow of tokens on the sphere]]", "[[At least three dimensions]]", "[[Almost every initial token configuration]]"]
shows: ["[[Token clustering]]"]
independent-of: [target, initialization, objective, algorithm]
architectures: ["[[Transformers]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let $N \ge 2$ and suppose there are [[at least three dimensions]]. Then at every inverse temperature $\beta \ge 0$, for Lebesgue almost every initial configuration, the tokens of the [[self-attention flow of tokens on the sphere]], and of its unnormalized variant, converge to a single point: there is $x^\star \in \mathbb{S}^{d-1}$ with

$$\lim_{t \to \infty} x_i(t) = x^\star$$

for all $i \in [N]$. No bound on the inverse temperature is needed.

```quote
Fix $n\geq 2$, $d\geq 3$ and $\beta\geq 0$. Then the conclusion of Theorem 4.3 holds for both (SA) and (USA).
```

## Proof

The source states the theorem as a result of earlier work and does not prove it: "The following result is shown in [MTG17, CRMB24]" (its Section 6), Markdahl, Thunberg and Gonçalves, "Almost global consensus on the $n$-sphere", and Criscitiello, Rebjock, McRae and Boumal, "Synchronization on circles and spheres with nonlinear interactions"; it says it was made aware of the theorem after the first version of its own manuscript. Its Section 6 explains the mechanism of that proof, which is the one in the source's reference [CRMB24]: in $d > 2$ there is a continuum of directions in which all tokens can be moved at once, and since there are finitely many tokens one can find a direction that brings all of them closer, whereas in $d = 2$ the natural perturbations have to select which tokens move.

## Remarks

- The source says that the restrictions on $\beta$ provided by [[Tokens cluster to one point for a small inverse temperature]] and [[Tokens cluster to one point for a large inverse temperature]] are specific to the two-dimensional case; [[Tokens cluster to one point at zero inverse temperature]] needs no bound on the inverse temperature either, at every $d \ge 2$.
- The source's Remark 6.2 draws a consequence: whenever the conclusion holds, neither flow has a smooth invariant measure. That consequence is not part of this statement.
