---
type: assumption
summary: The stored binary patterns are arranged in blocks of descendants generated from latent ancestor patterns, with correlation strength rho between each descendant and its ancestor and correlation rho squared between descendants of one block.
axis: data
models: ["[[Hopfield network]]"]
source: "[[toya2000bistability]]"
locator: "Section II, Eqs. (2) and (3)"
review: draft
---

The stored patterns form a **two-stage hierarchy of binary patterns**. There are $\alpha N$ blocks (clusters) indexed by $\mu$ and $s$ descendant patterns in each block, indexed by $\nu$. Each block has a latent ancestor pattern $\zeta^\mu \in \{-1, +1\}^N$ whose components are independent and equal to $+1$ or $-1$ with probability $\frac{1}{2}$; the ancestor is not stored. For $0 \le \rho \le 1$, the descendant patterns are generated independently at each site by

$$\mathbb{P}\bigl(\xi^{\mu,\nu}_i = \pm 1 \mid \zeta^\mu_i\bigr) = \frac{1 \pm \rho\,\zeta^\mu_i}{2},$$

so that each descendant has correlation $\rho$ with its ancestor and two distinct descendants in one block have correlation $\rho^2$ in expectation, while patterns in different blocks are independent and have zero correlation.

> [!notation]
> - $N$ — the number of neurons of the network.
> - $\mu$ — an index over the $\alpha N$ blocks of the hierarchical ensemble.
> - $\nu$ — an index over the $s$ descendant patterns in one block.
> - $s$ — the number of patterns in each block of the correlated ensemble.
> - $\alpha$ — the loading rate: the number of blocks of correlated patterns per neuron, held fixed as $N \to \infty$.
> - $\rho$ — the correlation strength between a descendant pattern and its ancestor, $0 \le \rho \le 1$.
> - $\zeta$ — a latent ancestor pattern of a block: $\zeta^\mu$ is the ancestor of block $\mu$, a vector in $\{-1, +1\}^N$ with components $\zeta^\mu_i$.
> - $\xi$ — a descendant pattern: $\xi^{\mu,\nu}$ is descendant $\nu$ of block $\mu$, a vector in $\{-1, +1\}^N$ with components $\xi^{\mu,\nu}_i$.

```quote
For simplicity, we treat a two-stage hierarchy, which is one of the
simplest cases.
[...]
Each component $\xi_{i}^{\mu,\nu}$ of
pattern $\mbox{\boldmath\(\xi\)}^{\mu,\nu}$ is a
random variable drawn from the following probability distributions,

$\displaystyle\mbox{P}[\xi_{i}^{\mu}=\pm 1]$
$\displaystyle=$
$\displaystyle\frac{1}{2},\ \ \ i=1,2,\cdots,N\,\ \mu=1,2,\cdots,p,$

(2)

$\displaystyle\mbox{P}[\xi_{i}^{\mu,\nu}=\pm 1]$
$\displaystyle=$
$\displaystyle\frac{1\pm b\xi^{\mu}_{i}}{2},\ \ \nu=1,2,\cdots,s$

(3)

with $0\leq b\leq 1$.
```

## Remarks

- The source writes the number of blocks as `p`, with loading rate `p/N`, and the correlation strength as `b`; we write the loading rate $\alpha$, the number of blocks $\alpha N$, and the correlation strength $\rho$.
- [[callegaris2026dmft]] use the same hierarchically correlated ensemble as its main example, with $p$ independent blocks of $s$ descendants and the ancestor distribution of Eq. (12) of that paper; the block size $s$ is held fixed as $N \to \infty$ there.
