---
type: result
summary: "With separate query and key factors the mean scores relax first; the student then finds its teacher in order d^2 log d samples if a gradient taken after this shift is nonzero, and not on that scale if it vanishes on all uninformed states."
rigor: proved
kind: corollary
provenance: published
source: "[[xu2026highdimensional]]"
locator: "Theorem 3 and Corollary 4, proofs in Appendix F"
assumes: ["[[Attention-indexed model]]", "[[Untied attention matrix]]", "[[Smooth loss of attention scores with weight decay above a threshold]]", "[[Untied attention factors with traces that differ at initialization]]", "[[The population loss is strongly convex in the attention means along the training path]]", "[[One fresh sequence per step with learning rate at most of order one over d log d]]", "[[Token dimension tends to infinity at a fixed number of tokens and heads]]"]
uses: ["[[Asymptotic freeness]]"]
models: ["[[Teacher-student setup]]"]
architectures: ["[[Transformers]]"]
about: ["[[Training dynamics of attention]]", "[[Information exponent]]"]
review: draft
---

Train one [[Untied attention matrix|untied attention matrix]] $A_1=U_1V_1^\top$ against a fixed teacher $A_2$, for a loss with six continuous derivatives, with a weight decay above a threshold that may depend on the interval of time. Suppose that at initialization the matrices of the student and those of the teacher are [[Asymptotic freeness|asymptotically free]], so that all their mixed moments carry no information. As $d\to\infty$ training has two timescales.

- **Fast**, over order $1/\eta$ steps: the mean $\frac{1}{\sqrt d}\operatorname{tr}A_1$ moves to the point $\bar m^\star$ where the loss is stationary in it, while the normalized moments of the matrices do not move.
- **Slow**, over order $d/\eta$ steps: the moments move, and the mean follows them.

Let $\gamma$ be the vector of the derivatives of the limiting population loss with respect to $\frac1d\operatorname{tr}A_1A_2^\top$ and $\frac1d\operatorname{tr}A_1A_2$, taken after the fast phase, and let $Q_2$ be the $2\times2$ matrix of the second moments of the teacher.

1. If $Q_2\gamma\neq0$, one of these two overlaps reaches a constant after a number of steps of order $d/\eta$, with probability tending to one. At $\eta\asymp1/(d\log d)$ this is of order $d^2\log d$ samples.
2. If the two derivatives, taken with the mean at $\bar m^\star$, vanish at every state in which student and teacher are free, then for every constant $c>0$ and every fixed $\tau$ the probability that an overlap reaches $c$ within $\tau d/\eta$ steps tends to zero.

```quote
Part (i) states that if the state selected by the fast dynamics exposes a nonzero gradient, weak recovery occurs after $\Theta(d^{2}\log d)$ samples. Part (ii) gives the complementary invariant-manifold mechanism: if the relevant cross-gradients vanish throughout the uninformative manifold, then weak recovery does not occur on the same sample scale.
```

> [!notation]
> - $A_1$ — the trained attention matrix.
> - $U_1$ — its first factor.
> - $V_1$ — its second factor.
> - $A_2$ — the fixed attention matrix of the teacher.
> - $\bar m$ — the normalized trace $\frac{1}{\sqrt d}\operatorname{tr}A_1$ of the student: the mean of its scores up to the covariance of the tokens. Here it is not a width.
> - $\gamma$ — the vector of the two derivatives of the limiting loss with respect to the overlaps of student and teacher.
> - $Q_2$ — the matrix of the second moments of the teacher.
> - $c$ — the threshold on the overlap.
> - $\tau$ — rescaled training time, on the slow scale.

## Proof

Appendix F. The source first proves the convergence of the means with the moments frozen, then controls the small gradient that remains in the means, which adds a drift to the moments on the slow scale, and then proves convergence of the moments as in the tied case (Theorem 3). Part 1 follows because the overlaps start with speed proportional to $Q_2\gamma$ (Eq. 42). Part 2 follows because the set of free states is then invariant under the limiting flow.

## Remarks

- **Training time.** The slow part holds on a fixed interval of rescaled time $\eta t/d$. The second case says only that nothing is learned on that scale. How long the student then takes is open in the source. In its simulations with one token, activations of higher degree leave the uninformed state more slowly (Figure 3, with batches of 4096 and no weight decay).
- For one token and the squared loss, a sufficient condition for the first case is that the mean slope of the activation of the student, after the shift, and that of the teacher are both nonzero (Section 4.2). The fast phase can repair a slope of the student that vanishes at the start. It cannot repair one of the teacher, which is fixed.
- In the tied case the push towards the teacher comes from the positive trace of the student and is there from the start: [[Tied attention finds its teacher after order d squared log d samples]].
- The conditions are stronger than in the tied case. The source assumes strong convexity along the path and factors of unequal size.
