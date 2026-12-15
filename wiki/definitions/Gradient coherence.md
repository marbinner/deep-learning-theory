---
type: definition
kind: quantity
summary: "The ratio of the expected inner product of two independent samples from a distribution of gradients to the expected squared norm of one sample, scaled by sample size for a sample of examples."
source: "[[chatterjee2020making]]"
locator: "Section 3, Equations (3) and (4); Section 4"
review: draft
---

Let $\mathcal{G}$ be a probability distribution on vectors in $\mathbb{R}^p$ with $\mathbb{E}[v^\top v] > 0$, and let $v$ and $v'$ be independent draws from $\mathcal{G}$. The **gradient coherence** of $\mathcal{G}$ is

$$\alpha(\mathcal{G}) := \frac{\mathbb{E}[v^\top v']}{\mathbb{E}[v^\top v]},$$

the expected inner product of two independent vectors divided by the expected squared norm of one. When the vectors are the gradients of the loss on individual training examples with respect to the parameters, $\alpha$ is the coherence of the per-example gradients. For a sample of $n$ examples, the source forms the quantity $n\alpha$, which it calls `m`-coherence after writing the sample size as `m`: in the orthogonal limit it is $1$, when all gradients are identical it is $n$, and intuitively it is the number of examples, including itself, that one example helps on average.

```quote
Thus, it serves as a natural scaling factor for the expected dot product, and we obtain a normalized metric for coherence (denoted by $\alpha$) from (1) and (2):

$$\boxed{\ \alpha:=\frac{\ell(w+h)-\ell(w)}{\displaystyle\E_{z\sim\mathcal{D}}\ [\ell_{z}(w+h_{z})-\ell_{z}(w)]}=\frac{\displaystyle\E_{z\sim\mathcal{D},z^{\prime}\sim\mathcal{D}}\ [g_{z}\cdot g_{z^{\prime}}]}{\displaystyle\E_{z\sim\mathcal{D}}\ [g_{z}\cdot g_{z}]}=\frac{\displaystyle\E_{z\sim\mathcal{D}}\ [\ g_{z}\ ]\cdot\E_{z\sim\mathcal{D}}\ [\ g_{z}\ ]}{\displaystyle\E_{z\sim\mathcal{D}}\ [g_{z}\cdot g_{z}]}=\frac{\displaystyle\E_{z\sim\mathcal{D}}\ [\ g_{z}\cdot g_{\ }]}{\displaystyle\E_{z\sim\mathcal{D}}\ [g_{z}\cdot g_{z}]}\ }$$

(3)

Thus, $\alpha$ is the change in the overall loss due to a small gradient step as a fraction of the maximum possible change in loss if each component of the loss could be optimized independently.

[...]

In a given sample, $\alpha$ is the average fraction of examples that each example helps or supports.
Thus, when analyzing experimental data, for a sample of size $m$, it is convenient to define a new quantity $\mcoherence$ as follows:

$$\boxed{\qquad\mcoherence:=m\cdot\alpha=m\cdot\frac{\displaystyle\E_{z\sim\mathcal{D},z^{\prime}\sim\mathcal{D}}\ [g_{z}\cdot g_{z^{\prime}}]}{\displaystyle\E_{z\sim\mathcal{D}}\ [g_{z}\cdot g_{z}]}\qquad}$$

Thus $m$-coherence in the orthogonal limit is 1 and in the identical case is $m$. Intuitively, $m$-coherence of a sample is the number of examples (including itself) that any one example helps on average.

[...]

Our notion of coherence is not specific to gradients (or optimization) but extends naturally to vectors in Euclidean spaces.
Let $\mathcal{V}$ be a probability distribution on a collection of $m$ vectors in an Euclidean space.
In accordance with (3), we define the coherence of $\mathcal{V}$ (denoted by $\alpha(\mathcal{V})$) to be

$$\alpha(\mathcal{V})=\frac{\displaystyle\E_{v\sim\mathcal{V},v^{\prime}\sim\mathcal{V}}\ [v\cdot v^{\prime}]}{\displaystyle\E_{v\sim\mathcal{V}}\ [v\cdot v]}$$
```

> [!notation]
> - $\mathcal{G}$ — a probability distribution on vectors in $\mathbb{R}^p$.
> - $v$ — a vector drawn from $\mathcal{G}$; $v'$ is an independent second draw.
> - $\alpha$ — the gradient coherence of $\mathcal{G}$: the expected inner product of two independent draws divided by the expected squared norm of one draw.

## Remarks

- The source writes the sample size as `m` and the resulting quantity as `m`-coherence; in the wiki's notation the number of training examples is $n$, and $m$ is a width, so the note writes the sample coherence as $n\alpha$ and quotes the source's name only as code.
- For a sample of $n$ examples with per-example gradients of equal norm, pairwise orthogonal gradients give $\alpha = 1/n$ and identical gradients give $\alpha = 1$; the source calls $1/n$ the orthogonal limit (Section 3).
- The definition is of a quantity and not of a condition of a setup; it has no `axis`. The statements that use it say on which parts of a setup they hold.
