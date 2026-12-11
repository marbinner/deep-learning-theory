---
type: definition
kind: object
summary: A feature model in which each non-linear feature vector is replaced by a Gaussian vector with the same mean and covariance, so that the model is linear in Gaussian inputs.
source: "[[hu2022universality]]"
locator: "Eqs. (7) and (8)"
models: ["[[Random features model]]"]
review: draft
---

Fix the first-layer weights $w_1, \dots, w_m$ of the [[Random features model (definition)|random features model]] once, and write $u_t \in \mathbb{R}^m$ for the vector of projections of training input $x_t$ on them, normalized so that each entry is of order one. The feature vector of the model is $r_t = \varphi(u_t)$, the activation applied to each entry. Its **Gaussian surrogate** replaces $r_t$ by

$$s_t = \mu_0\, 1 + \mu_1\, u_t + \mu_2\, z_t ,$$

where $1$ is the all-ones vector, $z_t \sim \mathcal{N}(0, I_m)$ are independent of the inputs, and

$$\mu_0 = \mathbb{E}\big[\varphi(G)\big], \qquad \mu_1 = \mathbb{E}\big[G\,\varphi(G)\big], \qquad \mu_2^2 = \mathbb{E}\big[\varphi(G)^2\big] - \mu_0^2 - \mu_1^2$$

for a standard normal $G$. The surrogate is a model that is linear in its inputs: its feature vector is Gaussian, and two of them are jointly Gaussian. Its mean and covariance are those of $r_t$ up to the terms of second and higher order in the inner products of the first-layer weights, which vanish as those weights become nearly orthogonal.

```quote
Fortunately, it has been observed by many authors (see, e.g., [9, 10, 11, 12, 13, 14, 17, 22, 23, 24], and also [25, 26, 8] in the context of random kernel matrices) that the random feature model considered above should be asymptotically equivalent to a Gaussian model, where we set the regressors in (2) to
$$\boldsymbol{r}_{t}=\boldsymbol{b}_{t}\overset{\text{def}}{=}\mu_{0}\boldsymbol{1}+\mu_{1}\boldsymbol{F}^{\mkern-1.5mu\mathsf{T}}\boldsymbol{g}_{t}+\mu_{2}\boldsymbol{z}_{t}.$$
(7)
Here, $\boldsymbol{1}$ denotes an all-one vector in $\mathbb{R}^{p}$, $\boldsymbol{z}_{t}\overset{\text{i.i.d.}}{\sim}\mathcal{N}(0,\boldsymbol{I}_{p})$ is independent of $\boldsymbol{g}_{t}$, and $\mu_{0},\mu_{1},\mu_{2}$ are three constants defined as follows. Let $z$ be a standard Gaussian random variable, then
$\displaystyle\mu_{0}$
$\displaystyle=\mathbb{E}\,[\sigma(z)],\quad\mu_{1}=\mathbb{E}\,[z\sigma(z)]\quad\text{and}$
(8)
$\displaystyle\quad\mu_{2}$
$\displaystyle=(\mathbb{E}\,[\sigma^{2}(z)]-\mu_{0}^{2}-\mu_{1}^{2})^{1/2}.$
```

> [!notation]
> - $r_t$ — the non-linear feature vector of training input $t$: the activation applied to $u_t$ entry by entry.
> - $s_t$ — the feature vector of the Gaussian surrogate for training input $t$.
> - $u_t$ — the vector of projections of training input $t$ on the first-layer weights, $u_{tj} = w_j^\top x_t$ when the weights have variance $1/d$ and the inputs are standard Gaussian, and $w_j^\top x_t/\sqrt{d}$ when both have norm $\sqrt{d}$.
> - $\mu_0$ — the mean of the activation at a standard normal argument.
> - $\mu_1$ — the size of the linear part of the activation at a standard normal argument.
> - $\mu_2$ — the size of what is left of the activation without its mean and its linear part.
> - $G$ — a standard normal random variable.
> - $z_t$ — the Gaussian part of the feature vector, one independent standard normal entry per feature.

## Remarks

- The source writes the activation as `\sigma`, the feature vector as `\boldsymbol{a}_t`, the surrogate vector as `\boldsymbol{b}_t`, the number of features as `p` and the input as `\boldsymbol{g}_t`; this note writes $\varphi$, $r_t$, $s_t$, $m$ and $x_t$. Its three constants are the `\mu_0`, `\mu_1` and `\mu_2` of its Eq. (8); [[Asymptotic test error of random features ridge regression]] writes the third of them with another letter, for the same activation.
- The constants are the first two coefficients of the activation in the Hermite basis and the size of everything above them. The surrogate keeps the constant and the linear part and replaces the rest by independent Gaussian noise with the matching variance, which is why it is exact for a linear activation and an approximation for a non-linear one.
- The surrogate is not a different distribution of the data: it is a different model of the same data, and the two are compared at the same $n$ samples, the same labels and the same penalty.
