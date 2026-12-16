---
type: assumption
summary: The data distribution is a finite Gaussian mixture whose components are labelled by the conditioning class and all share one covariance matrix.
axis: data
source: "[[wu2024theoretical]]"
locator: "Eq. (1.1)"
review: draft
---

The data distribution over inputs $x$ and class labels $y\in\mathcal{Y}$ is
$$q(x) = \sum_{y\in\mathcal{Y}} \rho_y \mathcal{N}(x; \mu_y, \Sigma), \qquad \rho_y\ge 0, \quad \sum_y \rho_y=1,$$
with one covariance matrix $\Sigma$ shared by every class component; the class label $y$ indexes the component with mean $\mu_y$ and weight $\rho_y$.

```quote
Specifically, we consider the data distribution $p_{\ast}$ which takes the following form

$\displaystyle p_{\ast}\overset{d}{=}\sum_{y\in\mathcal{Y}}w_{y}{\sf{N}}(\mu_{y},\Sigma).$

(1.1)

Here, we use $y$ to denote the class label which takes value in a finite set $\mathcal{Y}:=\{1,2,\ldots,|\mathcal{Y}|\}$.
Given any class label $y\in\mathcal{Y}$, $(\mu_{y},\Sigma)\in\mathbb{R}^{d}\times\mathbb{R}^{d\times d}$ gives the center and the covariance matrix for the Gaussian component that corresponds to $y$.
In addition, $w_{y}\in\mathbb{R}_{\geq 0}$ stands for the component weight for class $y\in\mathcal{Y}$, which satisfies $\sum_{y\in\mathcal{Y}}w_{y}=1$.
```

> [!notation]
> - $q$ — the data density, conditional on the class when written $q(\cdot\mid y)$.
> - $\rho_y$ — the weight of class $y$; the source writes `$w_y$`.
> - $\mu_y$ — the mean of the Gaussian component of class $y$.
