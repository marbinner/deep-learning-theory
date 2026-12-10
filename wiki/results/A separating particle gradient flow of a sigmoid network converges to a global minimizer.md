---
type: result
summary: For a single-hidden-layer network with a sigmoid activation and a convex loss, a particle gradient flow that starts with every output weight at zero and converges reaches a global minimizer of the regularized risk.
rigor: proved
kind: proposition
provenance: published
source: "[[chizat2018global]]"
locator: "Proposition 4.2"
assumes: ["[[Partially one-homogeneous parameterization]]", "[[Separating initialization]]", "[[Convex loss with a Lipschitz differential]]", "[[Wasserstein gradient flow]]", "[[Inputs with finite fourth moments]]"]
independent-of: ["target", "regime"]
uses: ["[[A separating Wasserstein gradient flow of a partially one-homogeneous model converges to a global minimizer]]", "[[Mean-field limit (definition)]]"]
models: ["[[Two-layer network]]"]
about: ["[[Global convergence in the mean-field regime]]"]
review: draft
---

Consider a single-hidden-layer network with the logistic sigmoid as activation $\varphi$ and the expected risk

$$R(f)=\int\ell\bigl(f(x),y\bigr)\,\mathcal{D}(\mathrm{d}x,\mathrm{d}y)$$

on the square-integrable functions of the inputs, where $\ell$ is the square loss or the logistic loss and $\mathcal{D}$ is the distribution of the inputs and labels. Write a neuron as an output weight $c$ and a position $\theta$ that holds its input weights and its bias, so that a distribution $\rho$ of the neurons computes the [[Mean-field limit (definition)|mean-field network]]

$$f_\rho(x)=\int c\,\varphi\bigl(\theta^\top (x,1)\bigr)\,\rho(\mathrm{d}c,\mathrm{d}\theta) ,$$

and let the regularizer be $V(c,\theta)=|c|$, the $\ell^1$ norm of the weights.

Let $\rho_t$ be the [[Wasserstein gradient flow]] of the corresponding measure-valued objective $F$, from an initial distribution whose support is the whole slice of zero output weight: every particle starts with output weight zero, and the positions fill the domain. Assume [[Inputs with finite fourth moments|that the input distribution has finite fourth moments]] and that the boundary condition 3.4-(iii)-(a) of the source holds. If $\rho_t$ converges in $W_2$ to a distribution $\rho_\infty$, then $\rho_\infty$ is a global minimizer of $F$.

```quote
Assume that $\rho_{x}$ has finite moments up to order $\min\{4,2d-2\}$, that the support of $\mu_{0}$ is $\{0\}\times\Theta$ and that boundary condition 3.4-(iii)-(a) holds. If the Wasserstein gradient flow of $F$ converges in $W_{2}$ to $\mu_{\infty}$, then $\mu_{\infty}$ is a global minimizer of $F$.
```

## Proof

In the source, Section 4.2: the lifting writes the sigmoid network as a partially 1-homogeneous problem, the support of zero output weight over the whole position domain satisfies the separation condition, and the moment condition gives the regularity of Assumptions 3.4. The conclusion is then [[A separating Wasserstein gradient flow of a partially one-homogeneous model converges to a global minimizer]].

## Remarks

- The source has to assume the boundary condition 3.4-(iii)-(a) explicitly, because the Sard-type regularity at infinity cannot be checked a priori ([[chizat2018global]], Section 4.2).
- The rectifier is not covered by this proposition: its differential has discontinuities, which prevents the gradient flow from being defined even for finitely many particles. The source proves a statement for a differentiable reparameterization of the same function class instead ([[chizat2018global]], Proposition 4.3).
- The statement is for the continuous-time flow of the population risk, not for a finite network trained for finitely many steps.
- The source writes the width as `N`, the parameter space as `\Omega`, the position domain as `\Theta`, the output weight as `w` and the parameter distribution as `\mu`; this note uses $m$, $\mathcal{W}$, $\mathcal{Z}$, $c$ and $\rho$.
