---
type: paper
title: "Approximation bounds for norm constrained neural networks with applications to regression and GANs"
authors: ["Yuling Jiao", "Yang Wang", "Yunfei Yang"]
year: 2023
venue: "Applied and Computational Harmonic Analysis 65, 249–278"
arxiv: "2201.09418"
doi: "10.1016/j.acha.2023.03.004"
summary: Proves an upper and a lower bound on the approximation error of ReLU networks whose layer norms obey a product bound, showing the norm constraint costs approximation power, and applies the bounds to regression and GANs.
review: draft
---

> [!notation]
> - $\kappa_\star$ — the bound on the norm constraint of the constrained class; the wiki reserves $K$ for a kernel, and the source writes the constraint with the Greek letter kappa.
> - $\kappa(\theta)$ — the norm constraint of equation (2.4) of the source: the norm of the output matrix times the product over the layers of the norms of the layer's weights and bias, each taken at least as one, in the induced infinity norm.
> - $\alpha$ — the smoothness index of the target class, with integer part $r$ and fractional part in $(0, 1]$.
> - $r$ — the integer order of the derivatives that the Hölder norm of the target bounds.
> - $c$ — a constant that depends only on $d$ and $\alpha$.

## What it shows

- An upper bound on the approximation error of the class $\mathcal{N}\mathcal{N}(W,L,\kappa_\star)$ of ReLU networks of width $W$ and depth $L$ whose weights meet the norm constraint $\kappa(\theta) \le \kappa_\star$: for a Hölder target of index $\alpha$, if the width is at least $c\kappa_\star^{(2d+\alpha)/(2d+2)}$ and the depth is logarithmic in $d+r$, the worst-case error over the unit ball of $\mathcal{H}^{\alpha}$ is at most of order $\kappa_\star^{-\alpha/(d+1)}$ (Theorem 3.2, part 1). The statement is [[A norm-constrained ReLU network approximates a Holder target with error of order K to the minus alpha over d plus one]].
- A matching lower bound through the Rademacher complexity of the class: if $d > 2\alpha$, then for every width and depth with the width at least $2$ the worst-case error is at least of order $(\kappa_\star\sqrt{L})^{-2\alpha/(d-2\alpha)}$ (Theorem 3.2, part 2), so the norm constraint $\kappa_\star$ slows the rate and the depth enters it against the network; an explicit constant version for the class $\mathcal{H}^{1}$ is Theorem 3.10. The statement is [[A norm-constrained ReLU network cannot approximate a Holder target faster than K root L to the minus two alpha over d minus two alpha]].
- The constraint bounds the Lipschitz constant: every network of the class is $\kappa_\star$-Lipschitz with respect to the infinity norm of the input — the layer norms are the induced infinity norms, the maximum absolute row sums of the weights and bias — and the paper recalls that by Huster et al. [2019] some $1$-Lipschitz functions such as $|x|$ are not representable in the class for any $\kappa_\star < 2$ (Section 3).
- Applications: convergence rates for regression by empirical risk minimization over the constrained class, including the over-parameterized regime, and the optimal rate for GANs with a norm-constrained discriminator (Section 4).

## Limits

- The bounds are for one fixed product of layer norms in the induced infinity norm, not for the spectral norm or the Euclidean Lipschitz constant; the paper's constraint and the Euclidean-norm product bound are related but not the same.
- There is a gap between the upper and the lower bound of Theorem 3.2, which the paper lists as future work (Section 5); the optimal rates in terms of the numbers of weights and neurons are known only without the norm constraint.
- The lower bound needs $d > 2\alpha$, so it says nothing about targets whose smoothness is large relative to the dimension, and the explicit version holds only for $\mathcal{H}^{1}$.
- The paper does not state a result for targets that are compositions of lower-dimensional maps.