---
type: result
summary: A steepest descent step in a matrix norm that rotations leave unchanged has the singular vectors of the gradient and singular values in the same order, so random or inverted spectra are no such step.
rigor: proved
kind: theorem
provenance: published
source: "[[shumaylov2026muon]]"
locator: "Theorem 2.1"
assumes: ["[[Steepest descent in a norm]]"]
uses: ["[[Preconditioned spectral descent]]"]
independent-of: [data, target, architecture, initialization, objective, regime]
review: draft
---

Let $G = U \operatorname{diag}(s) V^\top$ be the gradient of the objective with respect to one weight matrix. Suppose that it has full rank, so that its singular values $s_1, \dots, s_r$ are positive, and that they are all different. Let $\lVert \cdot \rVert$ be a matrix norm that is unitarily invariant: multiplying by orthogonal matrices from the left and from the right does not change it. Then a [[Steepest descent in a norm|steepest descent]] step in this norm is a step of [[preconditioned spectral descent]]. It is a negative multiple of

$$U \operatorname{diag}(h) V^\top \qquad \text{with} \qquad 0 \le h_i \le h_j \quad \text{whenever} \quad s_i < s_j .$$

A step that gives a larger weight to the direction of a smaller singular value is therefore steepest descent in no unitarily invariant norm. This excludes the powers of the singular values with a negative exponent (Freon with $c > 1/2$), an update that sets the largest singular values to zero, and pseudo-random values in the wrong order (Kaon). [[Muon]] gives all directions equal weights, which is the edge of what is allowed.

> [!notation]
> - $G$ — the gradient of the objective with respect to the weight matrix.
> - $U$, $V$ — the matrices of left and right singular vectors of $G$.
> - $s_i$ — the $i$-th singular value of $G$.
> - $r$ — the number of singular values of $G$, the smaller of its two dimensions.
> - $h_i$ — the weight that the step gives to the $i$-th singular direction.
> - $c$ — the exponent of Freon, which raises each singular value to the power $1 - 2c$.

```quote
A regularized steepest descent update w.r.t. a unitarily invariant matrix norm from $X_{k}$ is a preconditioned spectral descent update. On the other hand, a preconditioned spectral descent update from $X_{k}$ is a steepest descent update w.r.t. a unitarily invariant matrix norm only if $p_{k}$ preserves the order $\leq$ of the entries of $\sigma_{k}$.
```

```figure
id: spectral-step-weights
title: Weight that a step gives to each singular direction, for powers of the gradient's singular values
about: The weights of the Freon steps in the definition "Preconditioned spectral descent", a power 1 − 2c of the singular value, for singular values from one hundredth of the largest up to the largest. Both axes are relative to the direction of the largest singular value and logarithmic. The theorem says that a steepest descent step in a unitarily invariant norm never gives a smaller singular value a larger weight. A curve that falls from left to right breaks this rule, which happens for every c above 1/2. Gradient descent (c = 0) and Muon (c = 1/2) are drawn for comparison.
x: singular value, relative to the largest | 0.01 .. 1 | log
y: weight in the step, relative to that of the largest | 0.01 .. 100 | log
control: c | exponent *c* | 0 .. 1 step 0.05 | 0.75
series: the chosen exponent | x^(1 - 2*c)
series: Muon, *c* = 1/2 | 1
series: gradient descent, *c* = 0 | x
```

## Proof

In the source, Appendix D.1. A unitarily invariant norm depends on the singular values only, and symmetrically. Suppose that $s_i < s_j$ and $h_i > h_j$. Exchanging $h_i$ and $h_j$ leaves the norm of the step unchanged and increases its overlap with the gradient. So the step was not the one that lowers the loss most for its size.

## Remarks

- The source states the theorem without the condition that the singular values differ. If two of them are equal, the exchange changes nothing, and a norm whose unit ball has corners can allow unequal weights for them. The condition is added here for that reason.
- Some of the weights can be zero. In the nuclear norm, the sum of the singular values, the step has only the direction of the largest singular value.
- The powers with an exponent above one, $c < 0$, also keep the order. They are steepest descent in other Schatten norms.
- The theorem limits what the theory of steepest descent covers. The results on the direction that training selects, such as [[A converging run of Muon or momentum steepest descent points to a KKT point of the margin problem in its own norm]], start from a norm. They say nothing about updates with random or inverted spectra.
