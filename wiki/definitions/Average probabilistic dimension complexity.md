---
type: definition
kind: quantity
summary: "The smallest dimension of a random-feature embedding that approximates a hypothesis class to a given error for most target concepts drawn from a prior, uniformly over input distributions."
source: "[[karchmer2025power]]"
locator: "Definition 3.2"
review: draft
---

Let $\mathcal{H}$ be a hypothesis class of functions $h:\mathcal{X}\to\mathbb{R}$, let $\mu$ be a prior distribution over $\mathcal{H}$, and fix a loss $\ell$. The **average probabilistic dimension complexity** $\mathrm{adc}_{\varepsilon,\delta}(\mu)$ is the smallest positive integer $D$ for which there exists a distribution $\mathcal{E}$ over embeddings $\psi:\mathcal{X}\to\mathbb{R}^D$ such that, with probability at least $1-\delta$ over $h\sim\mu$, every input distribution $\nu$ satisfies

$$\mathbb{E}_{\psi\sim\mathcal{E}}\left[\inf_{a\in\mathbb{R}^D}\ \mathbb{E}_{(x,y)\sim\mathcal{D}_{h,\nu}}\bigl[\ell(\langle a,\psi(x)\rangle,y)\bigr]\right]\le\varepsilon.$$

Here $\mathcal{D}_{h,\nu}$ is the source distribution that draws inputs from $\nu$ and labels them by $h$.

```quote
The quantity $\mathrm{adc}_{\epsilon,\delta}(\mu)$, given a prior distribution $\mu$ over a hypothesis class $\mathcal{H}$, is the smallest positive integer $d$ such that there exists a distribution $\mathcal{E}$ over embeddings $\phi:X\rightarrow\real^{d}$, such that

$$\Pr_{h\sim\mu}\left[\forall\rho:\ \Expectation_{\phi\sim\mathcal{E}}\left[\inf_{\mathbf{w}\in\real^{d}}\mathcal{L}^{\mathcal{D}_{h,\rho}}(h,\langle\mathbf{w},\phi\rangle)\right]\leq\epsilon\right]\geq 1-\delta$$
```

> [!notation]
> - $\mathrm{adc}_{\varepsilon,\delta}(\mu)$ — the average probabilistic dimension complexity of $\mathcal{H}$ under the prior $\mu$, at error $\varepsilon$ and failure probability $\delta$.
> - ${D}$ — the dimension of the random-feature embedding; the source writes `d`, which this wiki reserves for the input dimension.
> - $\mathcal{E}$ — a distribution over embeddings $\psi$.
> - $\psi$ — a random feature map from the input space to $\mathbb{R}^D$.
> - $\mu$ — a prior distribution over the hypothesis class.
> - $\nu$ — an input distribution; the source writes `\rho`, which this wiki uses for gradient precision.
> - $h$ — a target function drawn from the hypothesis class.
> - $a$ — the coefficient vector of the linear combination of features.
> - $\varepsilon$ — the approximation error.
> - $\delta$ — the failure probability.

## Remarks

- The source's quantity is an average-case analogue of probabilistic dimension complexity: it asks for a random feature distribution that represents most targets under a prior, rather than every target in the class (Definition 3.2 and Section 3.1).
- In [[karchmer2025power]] the loss is the 0-1 loss $\ell_{01}$ for the approximation guarantee, while the learning assumption on the model uses squared loss; the source explains the conversion between them in the remark after Theorem 3.3.
- The note follows the wiki's convention for symbols: the source's `\epsilon` is written $\varepsilon$, its `\phi` is written $\psi$ so that $\varphi$ stays the activation function, its `\mathbf{w}` is written $a$, and its `\rho` for an input distribution is written $\nu$.
