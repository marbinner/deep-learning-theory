---
type: result
summary: For a threshold power-law transfer function with exponent at most one half, the fixed point is unstable at every finite gain, so the network is either chaotic or divergent and has no stable fixed point.
rigor: heuristic
provenance: published
source: "[[kadmon2015transition]]"
locator: "Section V.2, Eq. (48)"
assumes: ["[[Random recurrent rate network]]", "[[Threshold power-law transfer function]]", "[[Large network limit]]"]
independent-of: ["data", "target", "objective", "algorithm"]
shows: ["[[Chaotic dynamics]]"]
architectures: ["[[Recurrent networks]]"]
review: draft
---

Let a [[Random recurrent rate network]] have a [[Threshold power-law transfer function]] with exponent $\nu\le 1/2$. Then there is no stable fixed point at any finite gain: depending on the gain, the network is either in a stable [[Chaotic dynamics]] state or its activity diverges. For $\nu\le 1/2$ the network is chaotic even at small gain, in contrast to the threshold-linear case, where a stable fixed point exists below $g_c=\sqrt{2}$.

> [!notation]
> - $c$ — the subscript that marks the critical value, as in $g_c$.

```quote
An interesting result that is implied by Eq (40)
is that a stable FP exist only when

$$\nu>1/2.$$

(48)

In contrast, when $\nu\leq 1/2,$ the RHS of the FP stability condition,
(40), diverges indicating that no stable fixed point
solution exists for finite $g$, and depending on $g$, the system
is either in a stable chaotic state or diverges. This prediction is
confirmed by the numerical simulations, Fig. 2A,
in which the normalized variance of the fields $q(\infty)$ is
plotted as a function of $\nu$. For $\nu$ values of $0.5$ or smaller
the system is in a chaotic state even for small values of $g$.
```

## Derivation

The fixed-point stability condition, Eq. (40) of the source, contains the average of a power of the positive part of a Gaussian field. For $\nu<1/2$ the exponent of that power is below $-1$, so the average diverges for every value of the mean input, and for $\nu=1/2$ it diverges logarithmically; the right-hand side of the condition is therefore infinite and no finite gain can satisfy it. The source also explains the divergence: fields arbitrarily close to zero from above have a diverging derivative of the transfer function, which destabilizes the fixed point (Section V.2).

## Remarks

- The result is for the threshold power-law family. A finite network has a smallest positive field, so the source expects a fixed point to be stable at sufficiently small gain there; the statement is about the limit of many units.
- The source states that for $\nu\le 1/2$ the activity may instead diverge at large gain; the absence of a stable fixed point is the claim, not bounded chaos at every gain.
