---
type: assumption
axis: data
summary: Synthetic activations are sparse nonnegative combinations of 256 random unit feature directions in 64 dimensions, with a fraction of parent-child feature pairs nested so the child fires only with the parent.
source: "[[plascencia2026diffuse]]"
locator: "Section 3, The MAIS-O43 protocol, Generator"
review: draft
---

The data are generated from $m = 256$ true feature directions in $\mathbb{R}^d$ with $d = 64$, drawn independently from $\mathcal{N}(0, I_d)$ and normalized to unit length. A fixed permutation pairs features into 128 ordered parent–child candidate pairs; for nesting fraction $\gamma \in [0,1]$, the first $\lfloor 128\gamma \rfloor$ pairs are nested. Each sample draws independent Bernoulli indicators with probability $1/32$; for a nested pair $(i,j)$ the parent activity is $B_i$ and the child activity is $B_i B_j$, so the child never fires without the parent, while other features have activity $B_k$. Active coefficients are drawn uniformly from $[1,2]$, and the activation is $a = \Phi z$ with $z$ the sparse coefficient vector and $\Phi$ the matrix of feature directions. Each $\gamma$ uses $2^{18}$ fixed training samples and $2^{16}$ evaluation samples.

```quote
Fix $n=64$ ambient dimensions and $m=256$ true features. The dictionary $\Phi=[v_{1},\dots,v_{m}]\in\mathbb{R}^{n\times m}$ has i.i.d. $\mathcal{N}(0,I_{n})$ columns normalized to unit length; one fixed draw is used throughout. A fixed random permutation of $[m]$ pairs consecutive entries into 128 ordered parent–child candidate pairs. For nesting fraction $\gamma$, the first $\lfloor 128\gamma\rfloor$ pairs are declared nested. Each sample draws independent indicators $B_{i}\sim\mathrm{Bernoulli}(1/32)$; a nested pair $(i,j)$ sets activities $A_{i}=B_{i}$, $A_{j}=B_{i}B_{j}$ (the child never fires without its parent; child marginal $1/1024$), all other features keep $A_{k}=B_{k}$. Active coefficients are drawn from $\mathrm{Unif}[1,2]$, and the observation is $y=\Phi x$. Each $\gamma$ uses $2^{18}$ fixed training samples and $2^{16}$ fresh evaluation samples.
```

> [!notation]
> - $\Phi$ — the matrix of true feature directions, with columns of unit norm in $\mathbb{R}^d$.
> - $z$ — the sparse coefficient vector of a sample.
> - $\gamma$ — the nesting fraction: the fraction of the 128 parent–child pairs that are nested.
> - $a$ — the generated activation vector $\Phi z$.

## Remarks

The source writes the data dimension as `n`, the number of true features as `m`, the activation as `y`, and the coefficient vector as `x`; this page writes $d$, $m$, $a$ and $z$ to keep the wiki's $x$ and $y$ for inputs and labels. The source notes that the canonical nesting change also changes the child's marginal frequency: with the first $\lfloor 128\gamma\rfloor$ pairs nested, the expected ground-truth activation density decreases from $0.03125$ at $\gamma=0$ to $0.01611$ at $\gamma=1$, so effects along $\gamma$ combine dependence and rarity.
