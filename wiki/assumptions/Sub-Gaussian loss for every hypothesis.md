---
type: assumption
summary: The loss on one example is sub-Gaussian with the same parameter for every hypothesis, the condition under which a mutual information bound on the generalization error is stated.
axis: objective
source: "[[xu2017information]]"
locator: "Theorem 1"
review: draft
---

The loss $\ell(f, Z)$ on one example $Z$ drawn from the data distribution is $\kappa$-sub-Gaussian for every hypothesis $f$: for every real $u$,

$$\log \mathbb{E}\bigl[ \exp\bigl( u \, (\ell(f, Z) - \mathbb{E}\, \ell(f, Z)) \bigr) \bigr] \le \frac{u^2 \kappa^2}{2} .$$

A loss whose range lies in an interval of length $c$ satisfies this with $\kappa = c/2$, whatever the distribution of the example.

```quote
Suppose $\ell(w,Z)$ is $\sigma$-subgaussian under $\mu$ for all $w\in{\mathsf{W}}$, then [...] The theorem allows us to consider unbounded loss functions as long as the subgaussian condition is satisfied. For a bounded loss function $\ell(\cdot,\cdot)\in[a,b]$, $\ell(w,Z)$ is guaranteed to be $(b-a)/2$-subgaussian for all $\mu$ and all $w\in{\mathsf{W}}$.
```

> [!notation]
> - $Z$ — one example: an input together with its label.
> - $\kappa$ — the sub-Gaussian parameter of the loss on one example.
> - $u$ — the argument of the cumulant generating function of the loss.
> - $c$ — the length of an interval that contains the range of a bounded loss.

## Remarks

- The source writes the hypothesis `w`, the example `Z` and the parameter `\sigma`; here the hypothesis is $f$ and the parameter is $\kappa$, because $\sigma$ is the standard deviation of the label noise throughout the wiki and a subscript does not free it.
- The condition is on the loss as a function of the example, for every hypothesis at once; it is not a condition on the distribution of the labels, and the bound it supports holds for every data distribution.
- [[Generalization error is bounded by the input-output mutual information]] states the bound under this condition. A different condition, on the cumulant generating function of the loss at an independent pair of hypothesis and example rather than for every hypothesis, is also used by [[Generalization error is bounded by the individual-sample mutual information]], in its Theorem 2 and the second part of its Proposition 1; the paper notes that the sub-Gaussian condition here is not stronger than it (its Remark 1).
