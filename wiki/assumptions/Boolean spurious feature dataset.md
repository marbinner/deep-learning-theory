---
type: assumption
summary: "Two Boolean features on disjoint coordinates are correlated with strength q by mixing samples where they agree and disagree, and the label equals the core feature."
axis: [data, target]
source: "[[qiu2024complexity]]"
locator: "Section 2 and Appendix B.1.1"
review: draft
---

Let the input have dimension $d=c+s+u$ for positive integers $c,s,u$; in the parity analysis of Appendix B.1.1 the source additionally takes $c$ and $s$ even and $u$ odd without loss of generality, with $s \ll c$. A core feature $g_c:\{-1,+1\}^c\to\{-1,+1\}$ depends on the first $c$ coordinates of $x$, written $z_c$; a spurious feature $g_s:\{-1,+1\}^s\to\{-1,+1\}$ depends on the next $s$ coordinates, written $z_s$; and the remaining $u$ coordinates, written $z_u$, are irrelevant. Both features are unbiased under the uniform distribution on the Boolean hypercube, $\mathbb{E}[g_c(z_c)]=\mathbb{E}[g_s(z_s)]=0$, and each takes each of its two values with positive probability, so the conditional distributions are well defined (the source states this condition with the values `0` and `1`). For a correlation strength $\mathrm{q}\in[0,1]$, the input is drawn from the mixture that puts probability $\mathrm{q}$ on the uniform distribution conditional on $g_c(z_c)=g_s(z_s)$ and $1-\mathrm{q}$ on the uniform distribution conditional on $g_c(z_c)\neq g_s(z_s)$; the source assumes $\mathrm{q}\ge 1/2$ without loss of generality, since $\mathrm{q}<1/2$ is symmetric with the spurious feature $-g_s$, and the label is $y=g_c(z_c)$. The source writes the correlation strength as `\lambda`; this wiki writes it $\mathrm{q}$ because $\lambda$ is the penalty strength.

```quote
To rigorously examine the learning mechanisms of neural networks in the presence of spurious correlations, we propose a dataset that encapsulates features via Boolean functions. We create two boolean features on a set of variables: the core feature which completely predicts the label, and a spurious feature which is correlated to the core feature, but with smaller complexity. [...] We use $n\vcentcolon=c+s+u$ to denote the total dimensions of the vector where the remaining $u$ dimensions are irrelevant variables. For a boolean vector $x$, the coordinates associated with the functions $f_{c}$ and $f_{s}$ are denoted by $x_{c}\in\{+1,-1\}^{c},x_{s}\in\{+1,-1\}^{s}$ and we call them core coordinates/features and spurious coordinates/features respectively, while $x_{u}\in\{+1,-1\}^{u}$ represents the independent or noise coordinates. The spurious dataset is parameterized by constant $\lambda\in[0,1]$ that represents the confounder strength or correlation of the two features.
```

> [!notation]
> - $c$ — the number of coordinates of the core feature.
> - $s$ — the number of coordinates of the spurious feature.
> - $u$ — the number of irrelevant input coordinates.
> - $g$ — a Boolean feature of a block of input coordinates; $g_c$ is the core feature on $z_c$ and $g_s$ is the spurious feature on $z_s$.
> - $z$ — a block of input coordinates; $z_c$, $z_s$ and $z_u$ are the core, spurious and irrelevant blocks.
> - $\mathrm{q}$ — the strength of the correlation between the core and spurious features: probability $\mathrm{q}$ of agreeing features in the mixture.

## Remarks

- The source also studies a threshold staircase choice of $g_c$ and $g_s$ in which the two features are hierarchical rather than parities (Section 2); this note states the construction for arbitrary unbiased Boolean features.
- The source's total dimension is written `n`; this note uses the wiki's input dimension $d$.
