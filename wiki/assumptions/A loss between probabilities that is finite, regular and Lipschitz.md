---
type: assumption
summary: "The loss is the average over the data of a difference between two probability vectors that is nonnegative, zero only when they are equal, symmetric in the classes, finite for a one-hot target and Lipschitz in the prediction."
axis: objective
source: "[[liu2026emergent]]"
locator: "Appendix B.4, Definition 2"
review: draft
---

The loss is $\mathbb{E}\, D(\hat{\pi}(x), \pi^\star(x))$, where $\hat{\pi}(x)$ and $\pi^\star(x)$ are the probabilities that the student and the teacher softmax give on $x$. The function $D$ has the following properties for an aligned student.

- It does not change when two classes are exchanged in both arguments. It is nonnegative, and it is zero only when the two arguments are equal.
- It is finite and continuous when the teacher puts all its probability on one class.
- It is Lipschitz in its first argument, and differentiable there except where all the probability is on one class.

```quote
$D(q,p)$ is Lipschitz continuous in $q$ on the probability simplex for any $p$ when the student is aligned. [...] It is straightforward to check that commonly used MSE, KL divergence, and polynomials of $\|p-q\|^{2}$ are reasonable.
```

> [!notation]
> - $D$ — the difference between two probability vectors that the loss averages.
> - $\hat{\pi}(x)$ — the probability vector of the student on the input $x$.
> - $\pi^\star(x)$ — the probability vector of the teacher on the input $x$.

## Remarks

- The source calls such a loss reasonable. The cross-entropy minus the entropy of the teacher is the Kullback–Leibler divergence and is one of them.
