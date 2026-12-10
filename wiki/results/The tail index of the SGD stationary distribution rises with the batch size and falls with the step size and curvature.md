---
type: result
summary: With isotropic Gaussian inputs, the tail index of the SGD stationary distribution on linear regression rises with the batch size and falls with the step size, the input variance and the dimension.
rigor: proved
kind: theorem
provenance: published
source: "[[gurbuzbalaban2021heavy]]"
locator: "Theorem 4"
uses: ["[[SGD iterates on linear regression converge to a heavy-tailed stationary distribution]]"]
assumes: ["[[Linear regression (definition)]]", "[[One pass over the data in minibatches]]", "[[Data with finite moments of every order]]", "[[Gaussian inputs with an isotropic covariance]]"]
independent-of: ["initialization", "regime"]
quantity: ["[[Tail index]]"]
models: ["[[Linear regression]]"]
about: ["[[Heavy-tailed gradient noise]]"]
review: draft
---

Under the conditions of [[SGD iterates on linear regression converge to a heavy-tailed stationary distribution]], with the data condition strengthened to [[Gaussian inputs with an isotropic covariance]], the tail index $\alpha$ of the stationary distribution $\theta_\infty$ is strictly increasing in the batch size $B$, strictly decreasing in the learning rate $\eta$, strictly decreasing in the variance $\tau^2$ of the inputs, and strictly decreasing in the dimension $d = p$; the first three of these hold provided that $\alpha \ge 1$.

```quote
Assume (A3) holds. The tail-index $\alpha$ is strictly increasing in batch-size $b$ and strictly decreasing in stepsize $\eta$ and variance $\sigma^{2}$ provided that $\alpha\geq 1$. Moreover, the tail-index $\alpha$ is strictly decreasing in dimension $d$.
```

> [!notation]
> - $\alpha$ — the tail index.
> - $a$ — the product of the learning rate and the variance of the inputs.

## Proof

In the source, Appendix C.3. The proof writes the tail index as the value at which the growth function of the recursion equals one, with the product $a$ of the learning rate and the input variance as its argument, and proves the monotonicity from the convexity of that function in $a$ and in the order of the moment; the batch size and the dimension are treated separately.

## Remarks

- The theorem is stated for the isotropic Gaussian case; for other light-tailed data the source gives a lower bound on the tail index whose monotonicity it states, not the tail index itself.
- The statement's monotonicity in the variance is the reason the source gives for linking heavier tails to sharper minima: a larger variance in the inputs is a sharper quadratic, which lowers the tail index, and the source reads the resulting higher escape probability as an alternative view of why SGD prefers flat minima.
- The result is a comparison of stationary distributions at fixed algorithm parameters; it says nothing about the tail of the iterates after a fixed number of steps.
