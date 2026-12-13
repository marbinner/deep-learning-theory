---
type: assumption
summary: The target lies in a Besov ball of smoothness s, integrability index p and summability index q on the unit interval, a class that permits smoothness that varies across the input.
axis: target
source: "[[anato2026softmax]]"
locator: "Definition 2.1 and the paragraph after it"
review: draft
---

The target $f^\star$ lies in the closed ball of the Besov space $\mathcal{B}^{s}_{\mathsf{p},q}([0,1])$ of smoothness index $s > 0$, integrability index $1 \le \mathsf{p} \le \infty$ and summability index $1 \le q \le \infty$, of radius $\mathrm{M}_f$ in the Besov norm and of radius $\mathrm{B}_f$ in the supremum norm: its $m$-th modulus of smoothness decays fast enough that the Besov norm is finite and bounded by $\mathrm{M}_f$, and it is bounded by $\mathrm{B}_f$ everywhere. The Besov norm sums, across scales, the $L^{\mathsf{p}}$ sizes of the $m$-th forward differences of the target at each scale, weighted by the scale to the power $-s$; small $\mathsf{p}$ penalizes spatially concentrated irregularities less strongly, so the class with $\mathsf{p} \in [1,2)$ contains functions whose smoothness varies across the input domain. The indices $s$, $\mathsf{p}$, $q$ and the radii are fixed by the statement that uses the assumption, and in the source the risk guarantees assume that the task distribution of every task is supported on this ball.

> [!notation]
> - $s$ — the smoothness index of the Besov space that the target lies in: how quickly the $m$-th forward differences of the target decay as their scale decreases.
> - $\mathsf{p}$ — the integrability index of the Besov space that the target lies in: how strongly spatially concentrated irregularities are penalized. The source writes `$p$`; this wiki writes it upright to keep it apart from $p$, the number of trainable parameters.
> - $q$ — the summability index of the Besov space: how the differences are summed across scales.
> - $\mathrm{M}_f$ — the radius of the Besov ball that the target lies in, in the Besov norm. The source writes the radius with the italic `M` and the subscript `f`; this wiki writes it upright, because `M` is the model throughout the wiki and a subscripted italic letter still reads as the letter.
> - $\mathrm{B}_f$ — the radius of the Besov ball that the target lies in, in the supremum norm. The source writes `$B_{f}$`; this wiki writes it upright, because $B$ without a subscript is the batch size throughout the wiki.

```quote
For the risk guarantees below, we assume $s>(1/p-1/2)_{+}$ and the task distribution $\Pi$ satisfies $\Pi(\mathcal{B}_{p,q}^{s}(M_{f},B_{f}))=1$ . Thus, each training and test regression function belongs to this ball almost surely.
```

## Remarks

- The Besov norm is built from the $m$-th forward difference at a scale, which vanishes for polynomials of degree less than $m$, and from its $L^{\mathsf{p}}$ norm over the interval; the source gives the norm in Definition 2.1 and reads it through Giné and Nickl (2015).
- The integrability index is written $\mathsf{p}$ here because the wiki's $p$ is the number of trainable parameters; every formula above and in the statements that assume this condition uses the upright spelling.
- The condition $s > (1/p - 1/2)_{+}$ is part of every risk guarantee of the source and is read here with the ball; the statements say which of them it restricts.
