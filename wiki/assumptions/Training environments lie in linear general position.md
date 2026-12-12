---
type: assumption
summary: "The input second-moment matrices and the input-noise covariances of the training environments span enough directions that, for every nonzero vector, their span has more than d - r dimensions."
axis: data
source: "[[arjovsky2019invariant]]"
locator: "Assumption 8"
review: draft
---

A set of training environments lies in **linear general position** of degree $r$ when there is some $r \in \mathbb{N}$ with more than $d - r + \frac{d}{r}$ environments, and for every nonzero vector $v$ the vectors

$$Q v - \kappa$$

taken over the training environments span a space of dimension greater than $d - r$. Here $Q$ is the second-moment matrix $\mathbb{E}\left[x x^\top\right]$ of the inputs of an environment, and $\kappa$ the covariance $\mathbb{E}\left[x \varepsilon\right]$ between its inputs and its label noise $\varepsilon$, which the source writes with an environment superscript on each. Intuitively, the assumption limits the extent to which the training environments are co-linear: each environment in linear general position removes one degree of freedom in the space of invariant solutions.

```quote
A set of training environments $\mathcal{E}_{\text{tr}}$ lie in linear general position of degree $r$ if $|{\mathcal{E}_{\text{tr}}}|>d-r+\frac{d}{r}$ for some $r\in\mathbb{N}$, and for all non-zero $x\in\mathbb{R}^{d}$: $\dim\left(\mathrm{span}\left(\left\{\mathbb{E}_{X^{e}}\left[{X^{e}}{X^{e}}^{\top}\right]x-\mathbb{E}_{X^{e},\epsilon^{e}}\left[{X^{e}}\epsilon^{e}\right]\right\}_{e\in{\mathcal{E}_{\text{tr}}}}\right)\right)>d-r.$
```

> [!notation]
> - $r$ — the degree of the linear general position, a natural number.
> - $v$ — a nonzero vector of the input space, the vector the span is tested on.
> - $Q$ — the second-moment matrix of the inputs of an environment.
> - $\kappa$ — the covariance between the inputs and the label noise of an environment.
> - $\varepsilon$ — the noise of the label, in the covariance $\kappa$.

## Remarks

- The source states the condition for a nonzero vector `x`; this note calls it $v$ because the wiki's $x$ is a training example, and writes the condition with the second-moment matrix $Q$ and the vector $\kappa$ instead of the source's second-moment and input-noise matrices.
- The source's Theorem 10 proves that for any tuple of the vectors $\kappa$ the set of tuples of second-moment matrices that do not put the environments in linear general position has measure zero, so the condition fails only on a null set of environment second moments.
- The number of environments the condition needs depends on the rank $r$ of the representation: a representation of rank $r$ needs more than $d - r + \frac{d}{r}$ environments, which grows linearly in the input dimension for a rank-one representation.