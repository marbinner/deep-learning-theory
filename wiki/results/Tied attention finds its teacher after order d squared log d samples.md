---
type: result
summary: A tied attention matrix that starts with no information on its teacher gains an overlap of order one with it after order d^2 log d fresh samples, at the largest learning rate covered, if one first-order gradient of the loss is not zero.
rigor: proved
kind: corollary
provenance: published
source: "[[xu2026highdimensional]]"
locator: "Corollary 3, proof in Appendix D.4"
assumes: ["[[Attention-indexed model]]", "[[Tied attention matrix]]", "[[Smooth loss of attention scores with weight decay above a threshold]]", "[[Attention factors with bounded operator norm and converging spectral moments]]", "[[Attention student that starts uninformed about its teacher]]", "[[One fresh sequence per step with learning rate at most of order one over d log d]]", "[[Token dimension tends to infinity at a fixed number of tokens and heads]]"]
uses: ["[[SGD on a tied attention matrix follows an infinite hierarchy of spectral moments]]"]
shows: "[[Weak recovery of a signal]]"
models: ["[[Teacher-student setup]]"]
architectures: ["[[Transformers]]"]
about: ["[[Training dynamics of attention]]", "[[Information exponent]]"]
review: draft
---

Train one [[Tied attention matrix|tied attention matrix]] $A_1$ against a fixed teacher $A_2$, in the setting of [[SGD on a tied attention matrix follows an infinite hierarchy of spectral moments]] and from a [[Attention student that starts uninformed about its teacher|start that is uninformed about the teacher]]. Let $\Phi(q)$ be the limit of the population loss as a function of the second moments, and suppose that its derivative with respect to $q_{12}$ is not zero at the start. Measure what the student knows by the overlap of the two matrices without their traces, $\frac1d\operatorname{tr}\mathring A_1\mathring A_2$. Then there are constants $c>0$ and $0<\tau_-<\tau_+$, independent of the token dimension $d$, such that with probability tending to one the first step at which this overlap is at least $c$ in absolute value lies between

$$\frac{\tau_-\,d}{4\eta}\quad\text{and}\quad\frac{\tau_+\,d}{4\eta}.$$

At the largest learning rate that the theorem covers, $\eta\asymp 1/(d\log d)$, this is of order $d^2\log d$ steps, with one sample per step.

```quote
Then there exist constants $c>0$ and $0<T_{-}<T_{+}<\infty$ independent of $d$, such that [...] In particular, choosing the largest learning-rate scaling $\alpha_{d}=\Theta\left(\frac{1}{d\log d}\right)$ covered by Theorem 2 gives the weak recovery sample complexity
```

> [!notation]
> - $A_1$ — the trained attention matrix.
> - $A_2$ — the fixed attention matrix of the teacher.
> - $\mathring A_k$ — the $k$-th attention matrix minus the multiple of the identity that has the same trace.
> - $\Phi$ — the limit of the population loss as a function of the second moments of the matrices.
> - $q_{12}$ — the second moment $\frac1d\operatorname{tr}A_1A_2$.
> - $c$ — the threshold on the overlap.
> - $\tau_-$ — the lower end of the range of the recovery time, in rescaled units; $\tau_+$ is the upper end.

## Proof

Appendix D.4. The hierarchy gives the speed of the overlap at the start: minus twice the derivative of $\Phi$ with respect to $q_{12}$, times $\frac1d\operatorname{tr}A_1$, times $\frac1d\operatorname{tr}\mathring A_2^2$ (Eq. 17). All three factors are nonzero. So the overlap of the limiting path leaves zero at once, and the convergence of SGD to that path transfers the statement to finite $d$.

## Remarks

- **Why the start is not a trap.** A tied matrix is positive semi-definite and so has a positive trace. This isotropic part correlates with the varying part of the teacher through the loss and pushes the student towards it.
- If the matrix $A_1$ is trained directly from a start with zero trace, this push is absent. The source proves that if the two first-order cross-gradients vanish on the whole set of uninformed states, SGD does not find the teacher on the scale of $d^2\log d$ samples (Corollary 7). It relates this to the [[Information exponent|information exponent]] of a single-index model.
- The condition on the gradient holds for the squared loss with the same non-constant activation on student and teacher when the two have equal second moments at the start (remark after Corollary 3).
- The bound counts samples of SGD with these learning rates. It is not a lower bound for other algorithms, and it does not speak of a finite training set that is used repeatedly.
- What follows is a statement on the first overlap of order one. That the student goes on to match the teacher needs a further condition on the loss along the path (Appendix D.5).
