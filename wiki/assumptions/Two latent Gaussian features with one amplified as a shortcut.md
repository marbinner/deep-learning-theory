---
type: assumption
summary: "Two latent features drawn from a class-conditioned bivariate Gaussian are embedded into the input by amplifications: one feature is more predictive and the other more available."
axis: data
source: "[[hermann2024foundations]]"
locator: "Section 3"
review: draft
---

The data are a pair of latent features drawn from a class-conditioned bivariate Gaussian: the first component, $\mathrm{z}_s$, is the potential shortcut and the second, $\mathrm{z}_c$, is the core feature,

$$\mathrm{z} \mid y \sim \mathcal{N}\left( \begin{bmatrix} y\,\mathrm{m}_s \\ y\,\mathrm{m}_c \end{bmatrix}, \begin{bmatrix} 1 & \mathrm{c}_{sc} \\ \mathrm{c}_{sc} & 1 \end{bmatrix} \right),$$

with $|\mathrm{c}_{sc}| < 1$, and an input $x = \mathrm{a}_s\,\mathrm{z}_s\,v_s + \mathrm{a}_c\,\mathrm{z}_c\,v_c$ in which the two features enter through amplifications $\mathrm{a}_s, \mathrm{a}_c > 0$ along (approximately) orthonormal feature directions $v_s, v_c$. The **predictivity** of feature $i$ is $\mathrm{p}_i = \mathbb{P}(y = \mathrm{sign}(\mathrm{z}_i))$, which for the Gaussian likelihood fixes $\mathrm{m}_i = \sqrt{2}\,\mathrm{erf}^{-1}(2\mathrm{p}_i - 1)$; the **availability** of feature $i$ is its amplification $\mathrm{a}_i$ (the source also manipulates a second factor, nesting: its experiments set the nesting of both features to zero, and its theory of Section 6 does not treat nesting). In the experiments the shortcut is the less-predictive, more-available feature: $0.5 < \mathrm{p}_s < \mathrm{p}_c = 0.9$ and $\mathrm{a}_s / \mathrm{a}_c \geq 1$.

```quote
To systematically explore the role of predictivity and availability, we construct synthetic datasets from a generative procedure that maps a pair of latent features, [...] to an input vector [...] and class label $y\in\{-1,+1\}$. The subscripts $s$ and $c$ denote the latent dimensions that will be treated as the potential shortcut and core feature, respectively. [...] Through symmetry, the optimal decision boundary for latent feature $i$ is $z_{i}=0$, allowing us to define the feature predictivity $\rho_{i}\equiv\Pr(y=\textrm{sign}(z_{i}))$. [...] We posit two factors that influence availability of feature $i$, its amplification $\alpha_{i}$ and its nesting $\eta_{i}$. [...] To complete the data generative process, we combine embeddings by summation.
```

> [!notation]
> - $s$ — the subscript of the latent feature treated as the potential shortcut, in the source's subscripts $s$ and $c$: the source writes the two features by these subscripts, and this wiki keeps them.
> - $c$ — the subscript of the latent feature treated as the core feature, in the source's subscripts $s$ and $c$.
> - $\mathrm{z}$ — the vector of the two latent features, written with the subscript naming the feature: $\mathrm{z}_s$ the potential shortcut, $\mathrm{z}_c$ the core feature; upright because a bare `z` is a coordinate of the input space in this wiki's notation.
> - $\mathrm{m}$ — the class-conditional mean of a latent feature, written with the subscript naming the feature: the mean of feature $i$ given the label $y$ is $y\,\mathrm{m}_i$; upright because a bare `\mu` is the mean of a distribution in this wiki's notation.
> - $\mathrm{c}_{sc}$ — the correlation between the two latent features, with $|\mathrm{c}_{sc}| < 1$; upright because a bare `\sigma` is a standard deviation in this wiki's notation.
> - $\mathrm{p}$ — the predictivity of a latent feature, indexed by the feature: $\mathrm{p}_i$ is the probability that the label equals the sign of feature $i$, $\mathrm{p}_i = \mathbb{P}(y = \mathrm{sign}(\mathrm{z}_i))$; upright because a bare `\rho` is a correlation or a density elsewhere.
> - $\mathrm{a}$ — the amplification of a latent feature, indexed by the feature: the scaling factor of its embedding into the input; upright because a bare Greek alpha names an exponent or a rate elsewhere in this wiki.
> - $v$ — a feature direction, indexed by the feature: $v_s$ and $v_c$ are the two (approximately) orthonormal vectors along which the embeddings enter the input; written with the letter `v` because a bare `w` is a weight vector in this wiki's notation.
> - $\mathrm{A}$ — the diagonal matrix of the amplifications, which the theory of [[hermann2024foundations]] writes the generative model with as $x = \mathrm{A}\,\mathrm{z}$.
> - $\mathrm{sign}$ — the sign of a real number: one for a positive number, zero for zero and minus one for a negative number.
> - $\mathrm{erf}$ — the error function, with its inverse $\mathrm{erf}^{-1}$.

## Remarks

- The source writes the latent vector and the input in bold, with subscripts on the latent vector naming the two features; this wiki writes the latent vector upright, with the same subscripts, to keep it apart from a coordinate of the input space.
- The source's two feature names, shortcut and core, become the subscripts $1$ and $2$ in its theory section; this wiki keeps the names shortcut and core in words and writes the theory's statements with them.
- The source's experiments fix the input dimension at $100$ and the core predictivity at $0.9$, with the correlation between the latent features $0.6$, and vary the predictivity of the shortcut under the constraint that it is lower than the core's but still predictive, and the amplification ratio so that the shortcut is at least as available as the core (Section 4).
- The condition restricts the data only: the model, the objective and the algorithm are whatever the statement using it names. The theory of [[hermann2024foundations]] reads the same generative model as $x = \mathrm{A}\,\mathrm{z}$ with $\mathrm{A}$ the diagonal matrix of the amplifications, and computes in the two-dimensional latent space because its kernels depend on the inputs only through inner products and norms.
- The target of the model is the class-conditional sign of the latent features: the label $y$ is the sign of both features up to their predictivities $\mathrm{p}_i$, as the generative procedure of the source states (Section 3 of [[hermann2024foundations]]).
