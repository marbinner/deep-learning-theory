---
type: definition
kind: property
summary: "A representation is statistically nearly identifiable in the limit when any two minimizers of the expected loss differ, after a transformation from a chosen class, by a bounded amount."
source: "[[nelson2026statistical]]"
locator: "Section 3.1, Definition 1"
review: draft
---

Let $\mathcal{D}$ be a data distribution, let $\theta$ and $\theta'$ be parameters of a model, and let $e_\theta$ be the representation function at parameters $\theta$. For a class $\mathcal{G}$ of transformations of the representation space, the representation is **statistically $\varepsilon$-nearly identifiable in the limit** up to $\mathcal{G}$ if, for every pair of minimizers $\theta$ and $\theta'$ of the expected loss on $\mathcal{D}$, there is a transformation $\tau\in\mathcal{G}$ such that

$$\sup_x \lVert e_\theta(x) - \tau(e_{\theta'}(x)) \rVert \le \varepsilon,$$

with the supremum taken almost surely over the data distribution. The limit refers to the expected loss rather than the empirical loss on a finite sample. When $\varepsilon = 0$, the representation is statistically identifiable in the limit up to $\mathcal{G}$.

> [!notation]
> - $e_\theta$ — the representation function of the model at parameters $\theta$.
> - $\mathcal{G}$ — a class of transformations of the representation space.
> - $\tau$ — a transformation in $\mathcal{G}$.
> - $\varepsilon$ — the slack allowed between the representations of two minimizers.

```quote
Let $\mathbf{P}(x)$ denote some data distribution supported on $\mathcal{X}$. Consider a machine learning model $\mathcal{M}=\{\mathcal{L}_{\theta}:\theta\in\Theta\}$, and let $F:\theta\mapsto f_{\theta}$ be some deterministic transform of the model parameters yielding a representation function $f_{\theta}:\mathcal{X}\rightarrow\mathbb{R}^{D}$. Let $\mathcal{S}\subset\Theta$ be the set of minimizers of $\mathbb{E}_{x\sim\mathbf{P}(x)}[\mathcal{L}_{\theta}(x)]$. For some group $\mathcal{H}$ of functions from $\mathbb{R}^{D}$ to itself, we say that $(\mathbf{P},\Theta,\mathcal{L}_{\theta},F)$ is statistically $\epsilon$-nearly identifiable in the limit up to $\mathcal{H}$ if for every $\theta,\theta^{\prime}\in\mathcal{S}$, we have $\lVert f_{\theta}-h\circ f_{\theta^{\prime}}\rVert\leq\epsilon$ for some $h\in\mathcal{H}$.
```

## Remarks

- The definition is about minimizers of the expected loss, so it says nothing by itself about models trained by stochastic gradient descent on a finite sample.
- [[nelson2026statistical]] uses the class of rigid transformations and the class of invertible linear transformations; the case of a signed permutation is also considered there.
