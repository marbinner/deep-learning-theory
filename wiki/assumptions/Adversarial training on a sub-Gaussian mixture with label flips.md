---
type: assumption
summary: The clean inputs are a random-sign mixture around opposite class means plus sub-Gaussian noise of large total variance, and the observed labels differ from the clean ones with probability at most the noise level.
axis: target
source: "[[chen2021benign]]"
locator: "Section 3"
review: draft
---

The training sample is drawn i.i.d. from a distribution $\mathcal{D}$ on $\mathbb{R}^d \times \{-1, 1\}$. Each clean example $(\tilde x, \tilde y)$ of the clean distribution has its label $\tilde y = \pm 1$ with equal probability and its input

$$\tilde x = \tilde y\, \mu + \zeta,$$

where $\mu$ is a fixed vector and the coordinates $\zeta_1, \dots, \zeta_d$ of $\zeta$ are independent, zero-mean, sub-Gaussian variables with sub-Gaussian norm at most $1$. The observed distribution $\mathcal{D}$ has the same marginal distribution on $\mathbb{R}^d$ as the clean one and differs from it only in the labels: the total variation distance $\mathrm{d}_{\mathrm{TV}}(\mathcal{D}, \tilde{\mathcal{D}})$ is at most $\eta_{\mathrm{noise}}$, the noise level. By the standard coupling lemma the source cites, the observed and the clean example can then be coupled so that the probability that their labels differ is at most $\eta_{\mathrm{noise}}$; the independent label flip is a special case of the coupling, and the source's own description does not single it out. The source's Assumption 4.2 separately requires the total variance of the input noise to be large: $\mathbb{E}\lVert\zeta\rVert_2^2 \ge \kappa d$ for a constant $\kappa \in (0, 1]$, as Theorem 4.4 of the source takes it.

> [!notation]
> - $\tilde x$, $\tilde y$ — the input and the label of the clean example, before any label noise; the source writes them with a tilde.
> - $\tilde{\mathcal{D}}$ — the clean data distribution: inputs of the mixture above with their clean labels.
> - $\mu$ — the class-mean vector of the clean mixture: the inputs of the two classes are centred at $\mu$ and $-\mu$; the source writes it with a Greek mu.
> - $\zeta$ — the input noise of the clean example: a vector with independent zero-mean sub-Gaussian coordinates.
> - $\mathrm{d}_{\mathrm{TV}}$ — the total variation distance between the two distributions on $\mathbb{R}^d \times \{-1, 1\}$.
> - $\eta_{\mathrm{noise}}$ — the noise level: the upper bound on the total variation distance between the observed and the clean distributions, and, through the coupling of the source, on the probability that an observed label differs from its clean one. The source writes the noise level with the bare Greek letter eta, the same letter this wiki's registry reserves for the learning rate, so the subscript tells the two apart.
> - $\kappa$ — the constant of Assumption 4.2 of [[chen2021benign]]: the lower bound on the total variance of the input noise per dimension, taken in $(0, 1]$ by the source's Theorem 4.4.
> - $q$ — the conjugate exponent of the perturbation norm: $1/p + 1/q = 1$, where $p$ is the norm of the perturbation ball; the class-mean norm bound of the source's Theorem 4.4 is written with it.

```quote
Specifically, the clean data $(\widetilde{\mathbf{x}},\widetilde{y})\sim\widetilde{\mathcal{D}}$ is generated such that, for each data point $(\widetilde{\mathbf{x}},\widetilde{y})\in\mathbb{R}^{d}\times\{\pm 1\}$, we have $\widetilde{y}\sim\text{Unif}(\{\pm 1\})$ and $\widetilde{\mathbf{x}}=\widetilde{y}\bm{\mu}+\bm{\xi}$ where $\bm{\xi}\in\mathbb{R}^{d}$ and $\xi_{1},\xi_{2},\ldots,\xi_{d}$ are i.i.d. zero-mean sub-Gaussian variables with sub-Gaussian norm at most $1$. The actual data examples are sampled from a noisy distribution $\mathcal{D}$ which is close to the clean distribution $\widetilde{\mathcal{D}}$. Specifically, $\mathcal{D}$ can be any distribution over $\mathbb{R}^{d}\times\{\pm 1\}$ who has the same marginal distribution on $\mathbb{R}^{d}$ and the total variation distance $d_{\text{TV}}(\mathcal{D},\widetilde{\mathcal{D}})\leq\eta$ where $\eta$ denotes the noise level.
```

## Remarks

- The source writes the input noise as `ξ` and the norm of the class-mean vector as `\|\bm{\mu}\|_2`; this note keeps $\zeta$ for the input noise and $\mu$ for the mean vector. The source writes the noise level with the bare letter eta, which the wiki's registry reserves for the learning rate; this note writes it $\eta_{\mathrm{noise}}$.
- The model is the setting of [[chatterji2020finite]], which studies a maximum-margin linear classifier without an adversary; the source says its own data model is exactly the same as that paper's.
- The labels are not the target of the inputs: the observed ones differ from the clean ones with probability at most $\eta_{\mathrm{noise}}$, so the model is a [[Learning with noisy labels|noisy-labels]] setting on top of the [[Gaussian mixture classification task|Gaussian mixture]] with two clusters at $\pm\mu$. The condition on the sub-Gaussian norm at most $1$ is a scaling convention; Assumption 4.2 of the source requires the total variance $\mathbb{E}\lVert\zeta\rVert_2^2$ to be at least a fixed constant times the dimension, a condition the source shares with [[chatterji2020finite]], which states it in its own data model as $\mathbb{E}\lVert q\rVert^2 \ge \kappa p$.
