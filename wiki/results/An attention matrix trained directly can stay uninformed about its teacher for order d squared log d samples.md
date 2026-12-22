---
type: result
summary: If the first-order gradients towards the teacher vanish at every uninformed state, SGD directly on an attention matrix gains no overlap with its teacher within any fixed multiple of d^2 log d fresh samples.
rigor: proved
kind: corollary
provenance: published
source: "[[xu2026highdimensional]]"
locator: "Corollary 7 and Theorem 4, proofs in Appendix E"
assumes: ["[[Attention-indexed model]]", "[[Attention matrix trained directly]]", "[[Smooth loss of attention scores with weight decay above a threshold]]", "[[Attention student with zero trace and no overlap with its teacher]]", "[[One fresh sequence per step with learning rate at most of order one over d log d]]", "[[Token dimension tends to infinity at a fixed number of tokens and heads]]"]
excludes: "[[Weak recovery of a signal]]"
models: ["[[Teacher-student setup]]"]
architectures: ["[[Transformers]]"]
about: ["[[Training dynamics of attention]]", "[[Information exponent]]"]
review: draft
---

Train one attention matrix $A_1$ [[Attention matrix trained directly|directly]] against a fixed teacher $A_2$, from a [[Attention student with zero trace and no overlap with its teacher|start with zero trace and no overlap]]. Let $\Phi$ be the limit of the population loss as a function of the second moments of the matrices. Call a state uninformed if $\frac1d\operatorname{tr}A_1$, $\frac1d\operatorname{tr}A_1A_2$ and $\frac1d\operatorname{tr}A_1A_2^\top$ are all zero. Suppose that at every uninformed state the derivatives of $\Phi$ with respect to the last two are zero. Then for every threshold $c>0$ and every constant $\tau_{\max}$, the probability that one of the two overlaps, taken without the traces, reaches $c$ within $\tau_{\max}d/\eta$ steps tends to zero as $d\to\infty$. At the learning rates covered, this includes every fixed multiple of $d^2\log d$ steps, with one sample per step.

```quote
In particular, for any learning-rates covered by Theorem 4, $S$-SGD cannot achieve weak recovery within $\mathcal{O}(d^{2}\log d)$ samples.
```

> [!notation]
> - $A_1$ — the trained attention matrix.
> - $A_2$ — the fixed attention matrix of the teacher.
> - $\Phi$ — the limit of the population loss as a function of the second moments of the matrices.
> - $c$ — the threshold on the overlap.
> - $\tau_{\max}$ — the end of the interval of rescaled time $\eta t/d$, fixed as $d$ grows.

## Proof

Appendix E. Trained directly, the matrix has a closed description. The normalized traces and the two kinds of second moments converge, on every fixed interval of rescaled time, to the solution of finitely many differential equations (Theorem 4). In these equations the overlaps with the teacher are driven only by the two derivatives. If the derivatives vanish at every uninformed state, the set of these states is invariant under the equations, and a path that starts in it stays in it.

## Remarks

- **The other case.** If one of the derivatives is not zero at the start, in a direction in which the teacher has a signal, the overlap reaches a constant after order $d/\eta$ steps. This is order $d^2\log d$ samples at the largest learning rate covered (Corollary 7, part 1).
- **What the factorization changes.** A [[Tied attention matrix|tied matrix]] has a positive trace, which pushes it out of the uninformed state under a mild condition on the loss: [[Tied attention finds its teacher after order d squared log d samples]]. The source calls this an implicit bias of the architecture. In its simulations at $d=400$ with one token, and the second or the third Hermite polynomial as activation, the directly trained matrix stays near the uninformed state while the tied one learns the teacher (Figure 2). These runs use batches of 512 and no weight decay, so they illustrate the theorem and do not meet its conditions.
- The statement says that a wait of order $d^2\log d$ samples is not enough. It does not say how long the wait is.
- The source describes the obstacle as the one that the [[Information exponent|information exponent]] sets for single-index models: the first-order correlation with the teacher vanishes (Section 1).
