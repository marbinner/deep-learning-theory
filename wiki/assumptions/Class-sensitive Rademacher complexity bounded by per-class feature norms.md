---
type: assumption
summary: The class-sensitive Rademacher complexity of the hypothesis set at class margins is bounded by a complexity constant times a sum of class sample counts weighted by squared class feature norms over squared margins.
axis: architecture
source: "[[cortes2025balancing]]"
locator: "Section 5"
review: draft
---

Let the label space have $c$ classes, let $\psi:\mathcal{X}\times\mathcal{Y}\to\mathbb{R}^{d}$ be a feature map whose norms on the sample are at most $r$, and for each class $k$ let $r_k$ be the largest feature-map norm over examples of class $k$ and all labels $y$. For a margin vector $\rho=(\rho_1,\ldots,\rho_c)$ with $\rho_k>0$, suppose the empirical class-sensitive Rademacher complexity of the hypothesis set $\mathcal{F}$ on the sample of $n$ examples satisfies

$$\mathfrak{R}_n^{\rho}(\mathcal{F})\le\frac{\Lambda_{\mathcal{F}}\sqrt{c}}{n}\sqrt{\sum_{k=1}^{c}\frac{n_k r_k^2}{\rho_k^2}}\le\frac{\Lambda_{\mathcal{F}} r\sqrt{c}}{n}\sqrt{\sum_{k=1}^{c}\frac{n_k}{\rho_k^2}},$$

where $n_k$ is the number of training examples of class $k$ and $\Lambda_{\mathcal{F}}$ is a complexity constant of $\mathcal{F}$.

```quote
Let $\Phi$ be a feature mapping from ${\mathscr{X}}\times{\mathscr{Y}}$ to $\mathbb{R}^{d}$. Let $S\subseteq\left\{(x,y)\colon\left\|\Phi(x,y)\right\|\leq r\right\}$ denote a sample of size $m$, for some appropriate norm $\left\|\,\cdot\,\right\|$ on $\mathbb{R}^{d}$. Define $r_{k}=\sup_{i\in I_{k},y\in{\mathscr{Y}}}\left\|\Phi(x_{i},y)\right\|$, for any $k\in[c]$. As in the binary case, we assume that the empirical class-sensitive Rademacher complexity $\widehat{\mathfrak{R}}_{S}^{{\boldsymbol{\rho}}}({\mathscr{H}})$ can be bounded as:

$$\widehat{\mathfrak{R}}_{S}^{{\boldsymbol{\rho}}}({\mathscr{H}})\leq\frac{\Lambda_{{\mathscr{H}}}\sqrt{c}}{m}\sqrt{\sum_{k=1}^{c}\frac{m_{k}r_{k}^{2}}{\rho_{k}^{2}}}\leq\frac{\Lambda_{{\mathscr{H}}}r\sqrt{c}}{m}\sqrt{\sum_{k=1}^{c}\frac{m_{k}}{\rho_{k}^{2}}},$$
```

> [!notation]
> - $c$ — the number of classes.
> - $\psi$ — the feature map on inputs and labels. The source writes it `$\Phi$`.
> - $r$ — the bound on the norm of the feature map on the sample.
> - $\rho$ — the vector of class confidence margins.
> - $\Lambda_{\mathcal{F}}$ — the complexity constant of the hypothesis set. The source writes it `$\Lambda_{\mathscr{H}}$`.
> - $\mathfrak{R}_n^{\rho}(\mathcal{F})$ — the empirical class-sensitive Rademacher complexity of $\mathcal{F}$ at margins $\rho$. The source writes it `$\widehat{\mathfrak{R}}_{S}^{{\boldsymbol{\rho}}}({\mathscr{H}})$`.

## Remarks

The source notes that this form of bound holds for many commonly used hypothesis sets, including neural networks with a Frobenius or spectral norm complexity measure (Section 5). The wiki writes the number of examples as $n$ and the class counts as $n_k$ rather than the source's $m$ and $m_k$.
