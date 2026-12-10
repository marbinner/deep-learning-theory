---
type: assumption
aliases: [Uniformly stable algorithm]
summary: Replacing one training example changes the loss of the algorithm's output on any example by at most a small amount, in expectation over the algorithm.
axis: algorithm
source: "[[hardt2016train]]"
locator: "Definition 2.1"
review: draft
---

A learning algorithm $A$ is **uniformly stable** with parameter $\varepsilon_{\mathrm{stab}}$ if its [[Uniform stability parameter|uniform stability parameter]] is at most $\varepsilon_{\mathrm{stab}}$: for all training samples $S$ and $S'$ of size $n$ that differ in at most one example, and every example $(x,y)$,

$$\sup_{x,\,y} \; \mathbb{E}_{A}\Bigl[ \ell\bigl(f(x; A(S)), y\bigr) - \ell\bigl(f(x; A(S')), y\bigr) \Bigr] \le \varepsilon_{\mathrm{stab}} ,$$

with the expectation over the randomness of $A$.

```quote
A randomized algorithm $A$ is $\epsilon$-uniformly stable if
for all data sets $S,S^{\prime}\in Z^{n}$ such that $S$ and $S^{\prime}$ differ in at most one
example, we have

$$\sup_{z}\operatorname{\mathbb{E}}_{A}\left[f(A(S);z)-f(A(S^{\prime});z)\right]\leq\epsilon\,.$$

(2.3)

Here, the expectation is taken only over the internal randomness of $A.$
```

> [!notation]
> - $A$ — a learning algorithm: a map, possibly randomized, from a training sample to parameters.

## Remarks

- The source writes the loss `f(w;z)` and the parameters `w`; the wiki writes $\ell(f(x;\theta), y)$ and $\theta$.
- The definition counts a replacement of one example, and bounds the loss from above by $\varepsilon_{\mathrm{stab}}$; since the two samples may be swapped, it bounds the absolute difference by $\varepsilon_{\mathrm{stab}}$ as well, which is the form of the definition of Bousquet and Elisseeff for the removal of one example.
- It is stronger than the notions that average the change over the example, or that measure the change of the risk rather than of the loss: the supremum over examples bounds both averages, so the condition implies them.
- Being stable is a condition on the `algorithm`, but one that a statement can only establish from properties of the `objective` and the run: [[Stochastic gradient descent is uniformly stable for convex losses]] is the case of convex, smooth and Lipschitz losses.