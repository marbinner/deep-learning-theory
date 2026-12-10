---
type: assumption
summary: The distribution of a transformed input is close to the input distribution in expected Wasserstein-1 distance.
axis: data
source: "[[chen2020group]]"
locator: "Section 6"
review: draft
---

Let $G$ act on a Polish input space, let $g$ be sampled from the augmentation distribution, and let $\xi$ be an input. The augmentation is **approximately invariant in Wasserstein-1 distance** when the average optimal-transport cost between an input and its transformed version is finite and small. In the source's Euclidean notation, this condition is written

$$\mathbb{E}_{g\sim\mathbb{Q}}\mathcal{W}_{1}(\xi,g\xi)<\infty\quad\text{and small.}$$

```quote
we develop extensions of the results in Section 4 without assuming exact invariance. We only require approximate invariance $gX\approx_{d}X$ in an appropriate sense. [...] Let $\mathcal{X}$ be a Polish space. [...] When $\mathcal{X}$ is a Euclidean space and $d$ is the Euclidean distance, we denote $\mathcal{W}_{\ell_{2}}\equiv\mathcal{W}_{1}$ and refer to it as the Wasserstein-$1$ distance.
```

> [!notation]
> - $g$ — a transformation drawn from the augmentation distribution.
> - $G$ — the group of transformations applied by augmentation.
> - $\mathbb{Q}$ — the distribution from which each transformation is drawn.
> - $\xi$ — a generic input.
> - $\mathcal{W}_1$ — the Wasserstein-1 distance, the minimal expected transport cost between two probability measures.

## Remarks

- This is a quantitative relaxation of [[Exact invariance in distribution]], not a claim that the transformed distribution is equal to the original one.
- The quantity is an average over the augmentation distribution; it does not say how the transport is realized for an individual input.
- [[chen2020group]] uses it in Theorem 18 to separate an added invariance-bias term from a variance-reduction term in a Rademacher bound.