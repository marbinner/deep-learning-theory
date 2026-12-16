---
type: assumption
aliases: [Proportional limit of the two-stage model]
summary: "The number of features and the two sample sizes grow with the retained fraction and the two aspect ratios of the data held fixed."
axis: regime
source: "[[njaradi2026optimal]]"
locator: "Assumption 1"
models: ["[[Spiked covariance model]]"]
review: draft
---

Let $p$ be the number of features, $n_{\mathrm{u}}$ the number of unlabelled pretraining samples, $n_{\mathrm{l}}$ the number of labelled downstream samples, and $m$ the dimension of the retained representation. Assume $p/n_{\mathrm{l}} \to \gamma_{\mathrm{l}} \in (0,\infty)$, $p/n_{\mathrm{u}} \to \gamma_{\mathrm{u}} \in (0,\infty)$ and $m/p \to \alpha \in [0,1]$, and define the effective aspect ratio of the compressed downstream dataset $\gamma_{\mathrm{eff}} := m/n_{\mathrm{l}} \to \alpha \gamma_{\mathrm{l}}$; in particular $1 \le m \le p$. The results additionally assume $\gamma_{\mathrm{eff}} \neq 1$ (Section 3, and Theorem 1), a condition Assumption 1 does not carry.

In words, $\alpha$ is the fraction of dimensions kept, $\gamma_{\mathrm{u}}$ and $\gamma_{\mathrm{l}}$ the aspect ratios of the pretraining and downstream datasets, and $\gamma_{\mathrm{eff}}$ the aspect ratio of the downstream dataset after the projection onto the representation.

> [!notation]
> - $\gamma$ — an aspect ratio: a features-to-samples ratio, with an upright subscript naming the dataset; $\gamma_{\mathrm{eff}}$ is the aspect ratio after the projection onto the representation.
> - $\alpha$ — the fraction of dimensions kept, $m/p$.

```quote
Let the number of features be $p$, and $n_{l},n_{u},m$ be such that [...] In words, $\alpha$ is the fraction of dimensions to keep, $\gamma_{u}$ and $\gamma_{l}$ are the aspect ratios the prior and downstream datasets, and $\gamma_{\mathrm{eff}}$ is the effective aspect ratio of the compressed downstream dataset.
```

## Remarks

- This is Assumption 1 of [[njaradi2026optimal]]; Theorems 1 to 3 and Corollaries 1 to 4 hold under it.
- The condition is the [[Proportional asymptotics|proportional limit]] of this setting, with the aspect ratios holding for both datasets at once and $\gamma_{\mathrm{eff}}$ the aspect ratio of the downstream dataset after the projection.
- $\alpha = 0$ means $m/p \to 0$ while retaining at least the leading principal component; it does not mean $m = 0$.