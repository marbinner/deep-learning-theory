---
type: result
summary: At critical initialization with small pre-activation variance, an orthogonal hard-tanh network has an input-output Jacobian whose largest singular value stays bounded in depth, up to a depth the fraction of linear-regime units sets.
rigor: proved
kind: theorem
provenance: published
source: "[[pennington2017resurrecting]]"
locator: "Section 2.5.2, Eq. (22) and the paragraphs after it"
assumes: ["[[Orthogonal initialization]]", "[[Critical initialization with unit mean squared Jacobian factor]]", "[[The width is large and the depth is large]]"]
independent-of: [data, target, objective, algorithm]
uses: ["[[Input-output Jacobian]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Dynamical isometry]]"]
review: draft
---

Let a fully connected hard-tanh network — the activation whose slope is $1$ on $[-1, 1]$ and $0$ outside — have $L$ layers of width $m$, every weight matrix [[Orthogonal initialization|orthogonally initialized]] with scale $\mathrm{w}$, and every bias an i.i.d. Gaussian of variance $\sigma_b^2$, at a [[Critical initialization with unit mean squared Jacobian factor|critical initialization]] $\chi = \mathrm{w}^2 \pi_{\mathrm{lin}} = 1$, where $\pi_{\mathrm{lin}} = \operatorname{erf}(1/\sqrt{2 q^\star})$ is the fraction of units whose activation is in its linear regime and $q^\star$ the variance of the pre-activations at their fixed point. Then the largest singular value of the [[Input-output Jacobian|input-output Jacobian]] satisfies, for large $L$,

$$s_{\max}^2 = \frac{1 - \pi_{\mathrm{lin}}}{\pi_{\mathrm{lin}}}\left(\mathrm{e} L - \frac{\mathrm{e}}{2}\right) + O(L^{-1}),$$

and the variance of the eigenvalue distribution of $JJ^\top$ is $\frac{1 - \pi_{\mathrm{lin}}}{\pi_{\mathrm{lin}}} L$ at criticality. Moving along the critical line towards small pre-activation variance — towards $\mathrm{w} \to 1$, where $q^\star \to 0$ and $\pi_{\mathrm{lin}} \to 1$ — decreases the prefactor $\frac{1 - \pi_{\mathrm{lin}}}{\pi_{\mathrm{lin}}}$ to an arbitrarily small value, and the network achieves [[Dynamical isometry (definition)|dynamical isometry]] up to depth $L$ by choosing $q^\star$ small enough that $\pi_{\mathrm{lin}} \approx 1 - \frac{1}{L}$. The source states the strategy and the growth as its Eqs. (22) and the two paragraphs after it, in the large-width limit, at the fixed point $q^\star$ of the signal-propagation recursion.

```quote
In contrast, for hard tanh networks, $p(q^{*})=\erf(1/\sqrt{2q^{*}})$. Therefore, one can always move along the critical line in the $(\sigma_{w},\sigma_{b})$ plane towards the point $(1,0)$, thereby reducing $q^{*}$, increasing $p(q^{*})$, and decreasing, to an arbitrarily small value, the prefactor $\frac{1-p(q^{*})}{p(q^{*})}$ controlling the linear growth of both $\lambda_{\text{max}}$ and $\sigma_{JJ^{T}}^{2}$. So unlike either ReLU networks, or Gaussian networks, one can achieve dynamical isometry up to depth $L$ by choosing $q^{*}$ small enough so that $p(q^{*})\approx 1-\frac{1}{L}$.
```

> [!notation]
> - $\operatorname{erf}$ — the error function, the integral of the standard normal density.
> - $s_{\max}$ — the largest singular value of the [[Input-output Jacobian|input-output Jacobian]] $J$.
> - $\pi_{\mathrm{lin}}$ — the fraction of units whose activation is in its linear regime; for the hard-tanh activation $\pi_{\mathrm{lin}} = \operatorname{erf}(1/\sqrt{2 q^\star})$, which tends to $1$ as $q^\star \to 0$. The source writes it `p`.
> - $q^\star$ — the variance of the Gaussian limit of the pre-activations at the fixed point of the signal-propagation recursion.
> - $\chi$ — the mean of the squared singular values of one layer's Jacobian factor in a random deep network at large width; the mean squared singular value of the whole input-output Jacobian is $\chi^L$.
> - $\mathrm{w}$ — the scale of the layer's weights: the factor by which an orthogonally initialized matrix multiplies every vector; the square $\mathrm{w}^2$ is the variance of a Gaussian weight of the same scale before the factor $1/m$.

## Proof

In the source, Section 2.5.2. For orthogonal weights the S-transform of $W W^\top$ is $\mathrm{w}^{-2}$, which combined with the S-transform of the squared diagonal factor of the activation at Eq. (14) gives the S-transform of $J J^\top$ at Eq. (20); the maximum eigenvalue follows from the vanishing discriminant of the polynomial at Eq. (21), which is Eq. (22), and the large-$L$ asymptotics at criticality are the two lines after it. The variance of the eigenvalue distribution is computed the same way as for the Gaussian case, by expanding the functional inverse of the moment generating function of $J J^\top$ and applying their Eq. (18).

## Remarks

- The source writes the network with square weight matrices of width `N`, the fraction of units in the linear regime as `p`, and the base of the natural logarithm as `e`; this note writes the width $m$, the fraction $\pi_{\mathrm{lin}}$ and $\mathrm{e}$, as the wiki's notation requires. The source's orthogonal condition is `(W^l)^T W^l = sigma_w^2 I`, written here as $(W^{(l)})^\top W^{(l)} = \mathrm{w}^2 I$ in [[Orthogonal initialization]].
- The statement is about the conditioning of the Jacobian at initialization, in the large-width limit and with the pre-activations at their fixed point $q^\star$, which the source says is a good approximation for large $L$ when the signal-propagation recursion reaches the fixed point in a few layers (Section 2.2). It says what the source's Eq. (22) and the paragraphs after it say: that the prefactor of the linear growth can be made arbitrarily small by moving along the critical line, so that isometry holds up to any fixed depth $L$; it is not a claim that the prefactor vanishes as $L \to \infty$.
- The hard-tanh activation is the piecewise-linear activation with slope $1$ on $[-1, 1]$ and $0$ outside, the same activation the source calls `hard tanh`. The statement is about that activation, not about the smooth hyperbolic tangent; the source's experiments use the smooth tanh (Section 3).
- The same source proves the companion negative statements: [[A Gaussian initialization leaves the input-output Jacobian of a deep ReLU network ill-conditioned at depth]] for Gaussian weights, and that the linear growth is unavoidable for critical orthogonal ReLU networks, where $\pi_{\mathrm{lin}} = 1/2$ is fixed (Section 2.5.2, first sentence of the last paragraph).
