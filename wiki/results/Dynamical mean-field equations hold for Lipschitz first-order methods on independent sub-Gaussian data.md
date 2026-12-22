---
type: result
summary: "For a fixed number of steps of any first-order method with Lipschitz coordinate functions, the empirical laws of the weights and of the predictions converge to the dynamical mean-field equations."
rigor: proved
kind: theorem
provenance: published
source: "[[dandi2026rigorous]]"
locator: "Theorem 1.3"
assumes: ["[[Independent identically distributed sub-Gaussian design entries]]", "[[Independent sub-Gaussian pairs of planted and initial weights]]", "[[Lipschitz coordinate functions in a first-order method]]", "[[Proportional growth of the sample and the input dimension]]", "[[A fixed number of gradient steps as the dimension grows]]"]
uses: ["[[General first-order method on a data matrix]]"]
frameworks: ["[[Dynamical mean-field theory]]", "[[Cavity method]]"]
models: ["[[Generalized linear model]]"]
about: ["[[Effective dynamics of summary statistics]]"]
review: draft
---

Run $t$ steps of a [[General first-order method on a data matrix]], for a fixed $t$, as $n, d \to \infty$ with $n/d = \omega$ fixed. Consider the empirical distribution over the $d$ coordinates of the planted vector together with all iterates and gradients up to step $t$, and the empirical distribution over the $n$ examples of the planted projections together with all projections and loss derivatives up to step $t$.

The averages of every Lipschitz function under these two distributions converge in probability to its averages under two laws that the dynamical mean-field equations define step by step. In these equations each quantity is a correlated Gaussian term plus a memory term, a sum over the earlier steps with weights that are averaged derivatives.

```quote
Suppose assumptions (A1)-(A4) hold in Definition 1.1. Let $T\geq 0$, and fix $L$-Lipschitz functions $\phi:\mathbb{R}^{2T+2}\to\mathbb{R}$ and $\psi:\mathbb{R}^{2T+1}\to\mathbb{R}.$
```

> [!notation]
> - $g$ — the function that gives the label from the planted projection and the noise.
> - $\varepsilon$ — the label noise.

## Proof

Section 2 and the appendices of the source. The functions are first replaced by smooth ones. Then a single entry of the data matrix is set to zero, and the dependence of the other quantities on this entry is expanded by Taylor's formula. The remainder is controlled by bounds on the derivatives of the iterates in the entries of the matrix. This makes the [[Cavity method]] argument, by which physicists derive these equations, a proof.

## Remarks

- **How long it covers.** A fixed number of steps. No rate is given.
- **What is new is the proof.** The source says that the equations were known and were proved before for related classes of algorithms by other methods, and that its aim is a direct proof along the lines of the cavity argument.
- Full-batch gradient descent on a generalized linear model with labels $y = g(x^\top\theta^\star, \varepsilon)$ is an instance, if the derivative of the loss is Lipschitz in the prediction, the planted projection and the noise, and the noise is an independent standard Gaussian for each example.
- The theorem is about averages of Lipschitz functions. The training loss and the overlap of two iterates are averages of functions that can grow quadratically. The source names them among the quantities that the equations describe (Section 1.1), and the theorem as stated does not include them.
- For smooth functions a stronger form holds: the law of each single coordinate converges, and any two different coordinates become independent in the limit (Theorem 2.2).
