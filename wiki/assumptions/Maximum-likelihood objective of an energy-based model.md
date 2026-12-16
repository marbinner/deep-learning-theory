---
type: assumption
summary: "The parameters of an energy-based model are fitted by minimizing the expected negative log-likelihood, equivalently the Kullback–Leibler divergence from the data distribution to the model."
axis: objective
source: "[[nijkamp2020anatomy]]"
locator: "Section 2.1, Eqs. (3)–(4)"
review: draft
---

The training objective is the expected negative log-likelihood of the data under the model,

$$J(\theta) := -\mathbb{E}_{x\sim\mathcal{D}}\bigl[\log q_\theta(x)\bigr],$$

which differs by a constant independent of $\theta$ from the [[Kullback-Leibler divergence|KL divergence]] from the data distribution to the model. With the [[Energy-based model (definition)|energy potential]] $U_\theta$ and its normalizing constant $Z(\theta)$,

$$J(\theta) = \log Z(\theta) + \mathbb{E}_{x\sim\mathcal{D}}\bigl[U_\theta(x)\bigr].$$

```quote
In ML learning, we seek to find $\theta\in\Theta$ such that the parametric model $p_{\theta}(x)$ is a close approximation of the data distribution $q(x)$. One measure of closeness is the Kullback-Leibler (KL) divergence. Learning proceeds by solving

$\displaystyle\argmin_{\theta}\mathcal{L}(\theta)$
$\displaystyle=\argmin_{\theta}D_{KL}(q\|p_{\theta})$

(3)

$\displaystyle=\argmin_{\theta}\left\{\log Z(\theta)+E_{q}[U(X;\theta)]\right\}.$

(4)
```

> [!notation]
> - $J(\theta)$ — the expected negative log-likelihood of the model at parameters $\theta$, up to an additive constant; the source writes the data distribution as `q`.

## Remarks

- The source writes the data distribution as `q(x)` and the objective as `L(θ)`; this note writes $\mathcal{D}$ and $J$, because `q` is the model density and $L$ is the depth in the notation of the wiki.
- The objective is the same as minimizing the expected energy plus the log partition function; the two terms trade off lowering the energy of data points against raising the partition function.
