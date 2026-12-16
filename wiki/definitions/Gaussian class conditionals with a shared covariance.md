---
type: definition
kind: object
summary: A balanced binary classification distribution on R^d whose class-conditional inputs are Gaussians with opposite means and a common covariance matrix.
axis: [data, target]
source: "[[bhagoji2019lower]]"
locator: "Section 4, Problem setup"
review: draft
---

A **shared-covariance Gaussian binary classification task** on $\mathbb{R}^d$ is a balanced binary classification distribution with labels $\{\pm 1\}$: the label $y$ is equally likely to be $+1$ or $-1$, and conditional on $y$ the input $x$ has distribution $\mathcal{N}(y\mu,\Gamma)$, where $\mu\in\mathbb{R}^d$ is the class mean and $\Gamma$ is a positive-definite covariance matrix common to the two classes.

> [!notation]
> - $\mu$ — the class mean vector, with the two class means at $\mu$ and $-\mu$; the source writes it $\mu$.
> - $\Gamma$ — the positive-definite covariance matrix shared by the two class-conditional Gaussians.

```quote
Consider a labeled example $(X,Y)\in\mathbb{R}^{d}\times\{-1,1\}$ such that the example $X$ has a Gaussian conditional distribution, $X|(Y=y)\sim\mathcal{N}(y\mu,\Sigma)$, and $\Pr(Y=1)=\Pr(Y=-1)=\frac{1}{2}$.
```

## Remarks

- The source's labels are $\pm 1$ and the means are $\pm\mu$; the distributions of the two classes have equal priors and the same covariance $\Gamma$.
- The [[Gaussian model of robust classification]] is the isotropic special case of this task with covariance a scalar multiple of $I_d$ and $\lVert\mu\rVert=\sqrt{d}$. [[pydi2020adversarial]] studies the same shared-covariance model on the real line and with general means and variances in its Section 4; the statements here use the classification of [[bhagoji2019lower]].
- The task leaves the perturbation set free: the results on it state whether the adversary uses a closed, convex, absorbing and origin-symmetric unit set or its Euclidean ball.
