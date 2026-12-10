---
type: result
summary: "When the generative exponent of a Gaussian single-index model exceeds two, statistical-query algorithms need polynomially more samples than an unrestricted procedure."
rigor: proved
kind: corollary
provenance: published
source: "[[damian2024computational]]"
locator: "Section 6"
assumes: ["[[Gaussian single-index model (definition)]]"]
uses: ["[[Generative exponent]]"]
shows: ["[[Computational-statistical gap]]"]
independent-of: [architecture, initialization, objective]
models: ["[[Single-index models]]"]
review: draft
---

Let $(x, y)$ follow a [[Gaussian single-index model (definition)|Gaussian single-index model]] with generative exponent $k^\star > 2$. Then the model has a [[Computational-statistical gap]]: a procedure with no restriction on its running time returns the direction from $n = \tilde O\bigl(d/(\nu_{k^\star}^2 \delta^2)\bigr)$ samples, an algorithm that runs in time polynomial in $d$ returns it from $n \gtrsim d^{k^\star/2}$ samples, and no [[Statistical query algorithm (definition)|statistical-query algorithm]] that runs in time polynomial in $d$ returns it from fewer than $n \gtrsim d^{k^\star/2}$ samples.

```quote
Combined with the SQ and LDP-lower bounds, these results thus establish a sharp computation-to-statistical gap (under both the SQ and LDP frameworks) for the single-index problem as soon as ${k^{\star}}(\mathsf{P})>2$.
```

> [!notation]
> - $\delta$ — the accuracy to which the direction is recovered.

## Proof

The source draws the corollary in Section 6 from three of its results: [[Unrestricted estimation recovers a Gaussian single-index model in linearly many samples]] gives the upper bound with no restriction on computation, [[A partial-trace estimator recovers a Gaussian single-index model at the computational threshold]] gives the matching efficient algorithm, and [[Statistical-query algorithms need polynomially more samples for a Gaussian single-index model]] gives the lower bound for statistical-query algorithms. The low-degree lower bound of Theorem 3.5 gives the same rate for polynomial-time algorithms under the low-degree conjecture (Conjecture 3.4).

## Remarks

- The gap is relative to the statistical-query and low-degree frameworks; the source does not claim that no polynomial-time algorithm succeeds below $d^{k^\star/2}$ samples (Section 7).
- The source constructs, for every $k$, a smooth link function whose model has generative exponent $k$ (Theorem 5.1), so the exponent, and with it the scale of the gap, is not bounded.
- The statement is about the [[Single-index models|single-index model]] and not about a network trained on it; the efficient algorithm is the partial-trace estimator, not gradient descent.
