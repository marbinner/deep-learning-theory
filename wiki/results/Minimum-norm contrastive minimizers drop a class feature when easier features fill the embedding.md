---
type: result
summary: "For a linear model trained with the unsupervised spectral contrastive loss, the minimum-norm minimizer has zero weight on the class feature when its squared strength is not among the r largest entries of the variance tuple."
rigor: proved
kind: theorem
provenance: published
source: "[[xue2023which]]"
locator: "Theorem 5.1"
assumes: ["[[Sparse coding data with independent augmentation noise]]", "[[Linear model with p outputs]]", "[[Unsupervised spectral contrastive loss]]", "[[Minimum-norm global minimizer of the unsupervised contrastive loss]]", "[[Embedding dimension at most number of features]]"]
independent-of: [initialization]
about: ["[[Feature discovery under competition]]", "[[Simplicity bias]]"]
shows: []
review: draft
---

Consider the sparse coding data of [[Sparse coding data with independent augmentation noise]], the linear model of [[Linear model with p outputs]], the [[Unsupervised spectral contrastive loss]], its minimum-norm minimizer of [[Minimum-norm global minimizer of the unsupervised contrastive loss]], and the sizes of [[Embedding dimension at most number of features]]. If $r\le\kappa$ and the squared strength $\psi_1^2$ of the class feature is not among the $r$ largest elements of the tuple $\Lambda=[1,\psi_1^2,\psi_2^2,\psi_3^2/(\kappa-2),\dots,\psi_\kappa^2/(\kappa-2)]$ whose last $\kappa$ entries are the variances of the features, then with probability $1-o(1)$ there exists a global minimizer that does learn the class feature, but the minimum-norm minimizer $\theta^{**}$ satisfies $\lVert W^{**}v_1\rVert=0$: its weights have no component along the class feature direction. The source calls this feature suppression due to an easy irrelevant feature and limited embedding space.

```quote
Assume $p\leq K$. Let $L$ be the $(K+1)$-element tuple $\big[1,\phi_{1}^{2},\phi_{2}^{2},\frac{\phi_{3}^{2}}{K-2},\dots,\frac{\phi_{K}^{2}}{K-2}\big]$ whose last $K$ elements are the variances of features. If $\phi_{1}^{2}$ is not among the $p$ largest elements in $L$, then with probability at least $1-O(\frac{m^{2}n^{2}}{d})=1-o(1)$: (1) there exists a global minimizer $\bm{\Theta}^{*}$ of $\mathcal{L}_{\text{UCL}}$ such that $\|\bm{W}^{*}\bm{v}_{1}\|=\Omega(1)$, (2) However, the minimum norm minimizer $\bm{\Theta}^{**}$ satisfies $\|\bm{W}^{**}\bm{v}_{1}\|=0$.
```

> [!notation]
> - $\Lambda$ — the tuple $[1,\psi_1^2,\psi_2^2,\psi_3^2/(\kappa-2),\dots,\psi_\kappa^2/(\kappa-2)]$.
> - $\psi_k$ — the strength of feature $k$.
> - $\kappa$ — the number of latent features.
> - $v_1$ — the unit vector of the class feature direction.

## Proof

The source proves the theorem in Appendix E: it computes the minimum-norm solution of the unsupervised spectral contrastive loss through the marginals of the augmented data and shows that, when the embedding dimension is smaller than the number of features, the solution keeps only the $r$ most discriminative directions. The class feature is dropped when its squared strength is below the $r$-th largest element of $\Lambda$.

## Remarks

This is a statement about the minimum-norm global minimizer of a linear contrastive model, not about finite-time (S)GD; the source reports numerical gradient-descent experiments matching the threshold and experiments on convolutional networks where increasing embedding size alleviates suppression. The result is in the unsupervised contrastive setting, where the "label" is the example identity and the class feature is task-relevant but not the most discriminative direction. The source writes the variance tuple as `L`.
