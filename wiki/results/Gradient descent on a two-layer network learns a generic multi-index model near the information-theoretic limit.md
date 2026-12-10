---
type: result
summary: Layer-wise gradient descent on a two-layer network learns a generic polynomial multi-index model on Gaussian inputs up to vanishing test error, with a sample size near-linear in the dimension.
rigor: proved
kind: theorem
provenance: published
source: "[[zhang2026neural]]"
locator: "Theorem 1 and Corollary 3.1"
models: ["[[Multi-index models]]", "[[Two-layer network]]"]
assumes: ["[[Isotropic Gaussian covariates]]", "[[Multi-index model (definition)]]", "[[Low-degree polynomial target on a low-dimensional subspace]]", "[[Non-degenerate second-order information under the loss]]", "[[Small initialization of the first layer]]", "[[Layer-wise gradient descent]]", "[[Two-layer network (definition)]]", "[[Lipschitz loss that vanishes at the target]]", "[[Sample size at least near-linear in the input dimension]]"]
about: ["[[Feature learning in deep non-linear networks]]"]
review: draft
---

Let the inputs be [[Isotropic Gaussian covariates|standard Gaussian]], $x \sim \mathcal{N}(0, I_d)$, and let the target be a [[Low-degree polynomial target on a low-dimensional subspace|polynomial multi-index model]] $f^\star(x) = g(Ux)$ of degree $p_1$ whose $r$ index directions are orthonormal, with $r$ and $p_1$ absolute constants and $g$ having a bounded second moment under the standard normal. Let the loss $\ell(\hat y, y)$ be twice continuously differentiable, convex in its first argument, zero where the prediction equals the target, with $|\partial_{\hat y}\ell|$ and $|\partial^2_{\hat y}\ell|$ bounded by an absolute constant, and let the derivative at the zero prediction have zero mean, $\mathbb{E}[\varrho_i] = 0$ for $\varrho_i = \partial_{\hat y}\ell(0, y_i)$. Assume that the [[Non-degenerate second-order information under the loss|second-order matrix]] $M$ has rank $r$ and condition number $\mu_M = \Theta(1)$.

Train a [[Two-layer network (definition)|two-layer network]] by [[Layer-wise gradient descent|layer-wise gradient descent]] with a [[Small initialization of the first layer|first-layer initialization]] of radius $\varepsilon$, an activation $\varphi$ that is three times continuously differentiable, satisfies $\varphi'(0) = 0$, $\varphi''(0) = 1$ with a bounded third derivative, and can approximate every monomial to arbitrary precision in the sense of Assumption 6 of the source, first-stage steps $T_1 = o(\log d)$ and width $m = \tilde\Theta(1)$. Then for every sample size

$$n \gtrsim d \log d\, T_1^2 \mu_M^{2T_1} + d^{1 + 1/T_1} \mu_M^2$$

with $n, m \lesssim d^{D/4}$ for an arbitrarily large constant $D$, there are a learning rate, a weight decay and a second-stage step count $T_2$ such that, with probability at least $1 - O(d^{-D/2})$, the risk of the trained network is at most

$$\mu_M^{4 p_1 T_1} (\log d)^{4 p_1 + 1}\left(\frac{1}{\sqrt m} + \frac{1}{\sqrt n}\right)^{1/(\beta+1)},$$

where $D$ is a constant and $\beta$ is the exponent of the activation's monomial approximation. At $T_1 = \lceil\sqrt{\log d/\log\mu_M}\rceil$, under [[Sample size at least near-linear in the input dimension|the near-linear regime]], the risk is $o_d(1)$, the width is $d^{o_d(1)}$ and the total training time is $\tilde\Theta(d^2)$.

```quote
For any first stage training time $\mathrm{T}_{1}=o(\log d)$ and any sample size [...] there exists a proper choice of the hyperparameters and second stage training time $\mathrm{T}_{2}$ such that with probability at least $1-{\mathcal{O}}(d^{-D/2})$, the Algorithm 1 returns [...] In short, Theorem 1 states that we can learn the target up to the vanishing test error with the width $m=\widetilde{\Theta}(1)$ and the sample size $n\gtrsim d\log d\mathrm{T}_{1}^{2}\kappa^{2\mathrm{T}_{1}}+d^{1+\frac{1}{\mathrm{T}_{1}}}\kappa^{2}$.
```

> [!notation]
> - $\beta$ — the exponent of the monomial approximation property of the activation.
> - $D$ — an arbitrarily large absolute constant, in the failure probability and in the bound $n, m \lesssim d^{D/4}$.

## Proof

The proof is Appendices A and B of the source. The first stage is analysed as a power iteration on the empirical second-order matrix $M$: the gradient of a neuron is proportional to $M w_j$ while the network output stays near zero, so the weights align with the span of the $r$ signal directions and the finite-sample noise is suppressed. Too many steps collapse the weights onto the leading direction, which is why the first stage is stopped at the stated time. With the first layer fixed, the second stage is a random feature model of dimension $r$, and a Rademacher argument bounds its population risk.

## Remarks

- The exact sample size and width of the corollary are $n$ equal to $\mu_M^2 (\log d)^2 d^{1+2\sqrt{\log\mu_M/\log d}}$ times a large universal constant and $m = (\log d)^{8p_1(\beta+1)+1} d^{8p_1(\beta+1)\sqrt{\log\mu_M/\log d}}$; the note states their order.
- The source's Theorem 1 takes $T_1 = o(\log d)$ and requires $n,m \lesssim d^{D/4}$ for a constant $D$ throughout.
- The result is agnostic: it learns the target even though the loss used for training need not be the square loss, provided its derivative at the zero prediction has zero mean and its second-order matrix has full rank.
- The source says its result recovers the $d^2$ sample complexity of [[Gradient descent on a two-layer network learns a low-degree polynomial target]] at $T_1 = 1$, and that the improvement to $\tilde\Theta(d)$ needs a first stage longer than a constant number of steps.
- The source writes the degree as `p`, the number of directions as `r`, the index matrix as `U`, the condition number as `κ`, the monomial exponent as `β` and the failure constant as `D`; this note keeps them, renaming the degree to $p_1$ because the wiki reserves $p$ for the number of parameters.
