---
type: assumption
summary: At the optimal first-stage time the sample size is tilde Theta of the dimension and the width grows slower than any power of it, while a general first-stage time needs more samples.
axis: regime
source: "[[zhang2026neural]]"
locator: "Theorem 1 and Corollary 3.1, Section 3"
review: draft
---

The sample size is $\tilde\Theta(d)$ and the width is $d^{o_d(1)}$ at the first-stage time $T_1 = \lceil\sqrt{\log d/\log\mu_M}\rceil$ that Corollary 3.1 chooses, and both are bounded by a fixed power of the dimension, $n, m \lesssim d^{D/4}$ for an arbitrarily large constant $D$. For a general first-stage time $T_1 = o(\log d)$, Theorem 1 requires the larger sample size

$$n \gtrsim d\log d\, T_1^2 \mu_M^{2T_1} + d^{1+1/T_1}\mu_M^2,$$

which is $\tilde\Theta(d^2)$ at $T_1 = 1$ and $d^{1+1/T_1}$ for a constant $T_1 > 1$.

```quote
For any first stage training time $\mathrm{T}_{1}=o(\log d)$ and any sample size $$n\gtrsim d\log d\mathrm{T}_{1}^{2}\kappa^{2\mathrm{T}_{1}}+d^{1+\frac{1}{\mathrm{T}_{1}}}\kappa^{2}$$ [...] there exists a proper choice of the hyperparameters and second stage training time $\mathrm{T}_{2}$ such that with probability at least $1-{\mathcal{O}}(d^{-D/2})$, the Algorithm 1 returns [...] Consider $\mathrm{T}_{1}=\left\lceil\sqrt{\frac{\log d}{\log\kappa}}\right\rceil$. Under this, we further require [...] We note that the overall time complexity of Algorithm 1 is $\Theta(nmd\mathrm{T})$. Under the setup of Corollary 3.1, we have $\mathrm{T}=\widetilde{\Theta}(1)$, $m=\widetilde{\Theta}(1)$, and $n=\widetilde{\Theta}(d)$, yielding an overall time of $\widetilde{\Theta}(d^{2})$.
```

> [!notation]
> - $D$ — an arbitrarily large absolute constant, in the failure probability and in the bound $n, m \lesssim d^{D/4}$.
> - $\varrho$ — the derivative of the loss in the prediction, at the zero prediction, on one training example.
> - $M$ — the second-order matrix of the loss at the target, the expectation of $\varrho_i x x^\top$ over the data.
> - $\mu$ — the condition number of $M$: the ratio of its largest to its smallest non-zero eigenvalue.
> - $T_1$ — the number of steps of the first stage, on the first layer.
> - $T_2$ — the number of steps of the second stage, on the output layer.

## Remarks

- The source writes $\tilde\Theta$ for a quantity that hides factors of $d^{o_d(1)}$, so its $m = \tilde\Theta(1)$ is a width that grows slower than any power of $d$; this note writes that as $d^{o_d(1)}$.
- The corollary concludes that there are hyperparameters with a second-stage step count $T_2 = \tilde\Theta(1)$ for which the risk is $o_d(1)$ with probability $1-O(d^{-D/2})$; $T_2$ is chosen there, not part of this condition.
- The sample size in the corollary is a large constant times the squared condition number of the second-order matrix of the loss, times $(\log d)^2$, times a factor $d^{1+o_d(1)}$, which is $\tilde\Theta(d)$.
- The source assumes throughout that $n$ and $m$ are bounded by a fixed power of $d$, $n, m \lesssim d^{D/4}$, for technical convenience.
- The source writes the condition number as `κ`; this note writes $\mu_M$ because the wiki reserves `κ` for the condition number of the expected Hessian of the target in [[Gradient descent on a two-layer network learns a low-degree polynomial target]].
