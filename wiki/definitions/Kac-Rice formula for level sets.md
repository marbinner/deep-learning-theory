---
type: definition
kind: object
summary: The identity that writes the mean measure of a level set of a random field as an integral over its domain of the density of the field times the conditional expectation of the Jacobian factor.
source: "[[berzin2022kac]]"
locator: "Section 4, Proposition 4, Eq. (18)"
review: draft
---

Let $F: D \subset \mathbb{R}^p \to \mathbb{R}^q$ be a random field with $q \le p$, defined on an open region $D$ of the parameter space and continuously differentiable, and for $y \in \mathbb{R}^q$ let

$$\mathcal{C}_F(y) = \bigl\{\theta \in D : F(\theta) = y,\ \operatorname{rank}\nabla F(\theta) = q\bigr\}$$

be its regular level set at $y$, with $\nu_{p-q}$ the $(p-q)$-dimensional Hausdorff measure on it. The **Kac-Rice formula for level sets** states that, under the regularity and integrability hypotheses of the source — that the density $\rho_{F(\theta)}(y)$ exists for almost every $\theta$, and that one side of the identity is continuous in the level at $y$ — for almost every $y \in \mathbb{R}^q$,

$$\mathbb{E}\bigl[\nu_{p-q}\bigl(\mathcal{C}_F(y)\bigr)\bigr] = \int_D \rho_{F(\theta)}(y)\,\mathbb{E}\Bigl[\bigl(\det\bigl(\nabla F(\theta)\,\nabla F(\theta)^\top\bigr)\bigr)^{1/2} \Bigm| F(\theta) = y\Bigr]\,\mathrm{d}\theta .$$

The measure in the expectation is the measure of the fibre of $F$ at $y$, and the integrand is the probability density of $F(\theta)$ at $y$ times the conditional expectation of the volume distortion of $F$ there.

```quote
Using the coarea formula and by duality, we will prove the following proposition. [...] If $X$ satisfies the hypotheses ${\bm{H}_{1}}$ and (${\bm{H}_{2}^{\star}}$ or ${\bm{H}_{3}^{\star}}$), then for almost all $y\in\mathbb{R}^{j}$,
$$\mathbb{E}\left[\sigma_{d-j}(\mathcal{C}_{X}^{D^{r}}(y))\right]=\int_{D}{p}_{X(x)}(y)\mathbb{E}\left[H(\nabla\!X(x))\left|\kern 1.5pt\rule{0.0pt}{10.0pt}X(x)=y\right.\right]{\,{\rm d}}x.$$
```

> [!notation]
> - $F$ — the random field: a random map from the region $D$ into $\mathbb{R}^q$.
> - $D$ — the open region of parameter space on which the random field is defined.
> - $q$ — the dimension of the target of the random field; $q \le p$.
> - $\mathcal{C}_F(y)$ — the regular level set of $F$ at $y$: the parameter vectors in $D$ where $F$ equals $y$ and the Jacobian has rank $q$.
> - $\nu_{p-q}$ — the $(p-q)$-dimensional Hausdorff measure on a level set; when $p = q$ it is counting measure.
> - $\rho$ — a probability density of a random vector at a value: here the density of $F(\theta)$ at $y$.

## Remarks

- The source writes the random field `X`, the domain dimension `d`, the codomain dimension `j`, the density `p_{X(x)}`, the Jacobian factor `H(\nabla X)` and the Hausdorff measure `\sigma_{d-j}`. This wiki writes the field $F$ because $X$ is the matrix of training inputs, the dimensions $p$ and $q$ because $d$ is the input dimension and $p$ the number of parameters, the point $\theta$ because $x$ is an input, the density $\rho$ because $p$ is the parameter count, and $\nu$ because $\sigma$ is a standard deviation.
- The formula holds for almost every level $y$ under the hypotheses stated. The source devotes Chapter 3 to conditions under which it holds for every level, in particular for level zero (Proposition 6 and Theorem 7.2 of [[berzin2022kac]]).
- For a real-valued field, $q = 1$ and the level set is a level surface, whose $(p-1)$-dimensional measure is the subject of the formula. Setting $F$ to be the gradient of a scalar random function instead gives the count of critical points at level zero; that specialization is the form used in [[Saddle points in high dimensions]] and [[Spin-glass models of loss landscapes]].
