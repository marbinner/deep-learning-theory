---
type: assumption
summary: The activation is twice differentiable with bounded first two derivatives, has zero Gaussian mean and unit Gaussian variance, and has nonzero mean first derivative and zero mean second derivative.
axis: architecture
source: "[[wang2024nonlinear]]"
locator: "Assumption 3 and Assumption 4(c)"
implies: ["[[Bounded derivative of the activation]]"]
review: draft
---

Let $G\sim\mathcal{N}(0,1)$. The activation $\varphi:\mathbb{R}\to\mathbb{R}$ is twice differentiable, and there is a constant $C_\varphi>0$ such that $\lvert\varphi'(x)\rvert,\lvert\varphi''(x)\rvert\le C_\varphi$ for all $x\in\mathbb{R}$. Under the standard normal distribution its mean is zero and its second moment is one, and
$$a_\varphi:=\mathbb{E}[\varphi'(G)]\neq 0,\qquad \mathbb{E}[\varphi''(G)]=0.$$

```quote
#### Assumption 3 .

The activation $\sigma:\mathbb{R}\to\mathbb{R}$ is twice differentiable with
$\sup_{x\in\mathbb{R}}|\sigma^{\prime}(x)|,|\sigma^{\prime\prime}(x)|\leq\lambda_{\sigma}$
for some $\lambda_{\sigma}\in(0,\infty)$.
Under $\xi\sim\mathcal{N}(0,1)$, we have
$\mathbb{E}[\sigma(\xi)]=0$ and $\mathbb{E}[\sigma^{2}(\xi)]=1$.
Furthermore,

$$b_{\sigma}:=\mathbb{E}[\sigma^{\prime}(\xi)]\neq 0,\qquad\mathbb{E}[\sigma^{\prime\prime}(\xi)]=0.$$

(2.6)
```

> [!notation]
> - $G$ — a standard normal random variable.
> - $C_\varphi$ — the bound on the first two derivatives of the activation; the source writes it `\lambda_{\sigma}`.
> - $a_\varphi$ — the mean derivative of the activation at a standard normal argument; the source writes it `b_{\sigma}`.

## Remarks

- The source writes the activation as `\sigma` and its derivative bound as `\lambda_{\sigma}`; this note writes the wiki's activation $\varphi$ and $C_\varphi$, because $\sigma$ is a standard deviation and $\lambda$ is a ridge penalty in the wiki.
- The source states this condition for the activation and for the label function of the single-index teacher together in Assumption 4(c); the part for the link is recorded as [[Single-index teacher with normalized smooth link]]. It implies [[Bounded derivative of the activation]].
- The condition that $\mathbb{E}[\varphi''(G)]=0$ holds in particular for odd activations; the source uses it to rule out uninformative spikes in the conjugate kernel (paragraph after Assumption 3).
