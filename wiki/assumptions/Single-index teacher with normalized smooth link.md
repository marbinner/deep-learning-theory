---
type: assumption
summary: The noiseless label is a smooth single-index link of one deterministic unit direction, with zero Gaussian mean, unit Gaussian second moment, nonzero mean derivative and zero mean second derivative.
axis: target
source: "[[wang2024nonlinear]]"
locator: "Assumption 3 and Assumption 4(b) and (c)"
implies: ["[[Smooth link with bounded derivatives]]"]
review: draft
---

Let $G\sim\mathcal{N}(0,1)$. The noiseless label is $q(\beta_\star^\top x)$ for a deterministic unit vector $\beta_\star\in\mathbb{R}^d$, where the link $q:\mathbb{R}\to\mathbb{R}$ is twice differentiable with $\lvert q'(x)\rvert,\lvert q''(x)\rvert\le C_q$ for some constant $C_q>0$ and all $x\in\mathbb{R}$. Under the standard normal distribution the link has zero mean and second moment one, and
$$c_q:=\mathbb{E}[q'(G)]\neq 0,\qquad \mathbb{E}[q''(G)]=0.$$

```quote
#### Assumption 3 .

The activation $\sigma:\mathbb{R}\to\mathbb{R}$ is twice differentiable with
$\sup_{x\in\mathbb{R}}|\sigma^{\prime}(x)|,|\sigma^{\prime\prime}(x)|\leq\lambda_{\sigma}$
for some $\lambda_{\sigma}\in(0,\infty)$.
Under $\xi\sim\mathcal{N}(0,1)$, we have
$\mathbb{E}[\sigma(\xi)]=0$ and $\mathbb{E}[\sigma^{2}(\xi)]=1$.
Furthermore,

$$b_{\sigma}:=\mathbb{E}[\sigma^{\prime}(\xi)]\neq 0,\qquad\mathbb{E}[\sigma^{\prime\prime}(\xi)]=0.$$
[...]
training labels $\boldsymbol{y}\in\mathbb{R}^{n}$ have entries
$y_{i}=\sigma_{*}(\boldsymbol{\beta}_{*}^{\top}\boldsymbol{x}_{i})+\varepsilon_{i}$ where $\boldsymbol{\beta}_{*}\in\mathbb{R}^{d}$ is a
deterministic unit vector and
$\varepsilon_{i}\overset{iid}{\sim}\mathcal{N}(0,\sigma_{\varepsilon}^{2})$, and test data
$(\tilde{}\boldsymbol{X},\tilde{}\boldsymbol{y})$ is an independent copy of $(\boldsymbol{X},\boldsymbol{y})$.
[...]
The NN activation $\sigma:\mathbb{R}\to\mathbb{R}$ and label function
$\sigma_{*}:\mathbb{R}\to\mathbb{R}$ both satisfy Assumption 3, with
$b_{\sigma}:=\mathbb{E}[\sigma^{\prime}(\xi)]\neq 0$ and
$b_{\sigma_{*}}:=\mathbb{E}[\sigma_{*}^{\prime}(\xi)]\neq 0$.
```

> [!notation]
> - $q$ — the link function of the single-index teacher; the source writes it `\sigma_{*}`.
> - $\beta_\star$ — the deterministic unit direction of the single-index teacher; the source writes it `\boldsymbol{\beta}_{*}`.
> - $G$ — a standard normal random variable.
> - $C_q$ — the bound on the first two derivatives of the link; the source writes the common bound as `\lambda_{\sigma}`.
> - $c_q$ — the mean derivative of the link at a standard normal argument; the source writes it `b_{\sigma_{*}}`.

## Remarks

- The source writes the link as `\sigma_*` and its direction as `\boldsymbol{\beta}_*`; this note writes $q$ and $\beta_\star$, as [[Single-index teacher with sub-Gaussian label noise]] does. The source states the smoothness conditions for the activation and the link together in Assumption 3 and Assumption 4(c).
- The noise is stated separately in [[Gaussian label noise]]; the source assumes independent Gaussian label noise in Assumption 4(b), with the test sample an independent copy of the training sample.
- Together with [[Gaussian label noise]], this condition is a special case of [[Single-index teacher with sub-Gaussian label noise]]: a twice differentiable link with bounded first derivative is Lipschitz, zero Gaussian mean gives zero constant Hermite coefficient, and $\mathbb{E}[Gq(G)]=\mathbb{E}[q'(G)]=c_q\neq 0$ gives a nonzero linear coefficient.
