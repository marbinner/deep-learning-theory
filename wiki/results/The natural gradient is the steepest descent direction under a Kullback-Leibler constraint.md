---
type: result
summary: The negative natural gradient is the direction that decreases an objective most per unit of Kullback-Leibler divergence from the current model, in the limit of an infinitesimal step.
rigor: proved
kind: proposition
provenance: published
source: "[[martens2020natural]]"
locator: "Section 6"
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
review: draft
---

Let $h$ be an objective that depends on the parameters $\theta$ of a model with density $\rho_\theta$, and let $F(\theta)$ be the [[Fisher information matrix]] of the model. The negative [[Natural gradient descent|natural gradient]] is

$$-\tilde\nabla h = -F(\theta)^{-1}\nabla_\theta h(\theta) .$$

It is the direction of steepest descent of $h$ when distance in the space of models is measured by the Kullback-Leibler divergence: for $r \to 0$,

$$-\sqrt{2}\,\frac{\tilde\nabla h}{\lVert \nabla_\theta h \rVert_{F^{-1}}} = \lim_{r\to 0}\frac{1}{r}\arg\min_{\delta\ :\ \operatorname{KL}(\rho_{\theta+\delta}\Vert\rho_\theta)\le r^2} h(\theta+\delta) ,$$

where the norm is $\lVert u \rVert_{F^{-1}} = \sqrt{u^\top F(\theta)^{-1} u}$ for a vector $u$.

```quote
To make use of this connection, Arnold et al. (2011) proves for general PSD matrices $A$ that

$\displaystyle\frac{-A^{-1}\nabla h}{\|\nabla h\|_{A^{-1}}}=\lim_{\epsilon\to 0}\frac{1}{\epsilon}\argmin_{d:\|d\|_{A}\leq\epsilon}h(\theta+d)$,

where the notation $\|v\|_{B}$ is defined by $\|v\|_{B}=\sqrt{v^{\top}Bv}$.
Taking $A=\frac{1}{2}F$ and using the above Taylor series approximation to establish that
$\displaystyle\KL(P_{x,y}(\theta+d)||P_{x,y}(\theta))\to\frac{1}{2}d^{\top}Fd=\frac{1}{2}\|d\|^{2}_{F}$
as $\epsilon\to 0$, (Arnold et al., 2011) then proceed to show that
$\displaystyle-\sqrt{2}\frac{\tilde{\nabla}h}{\|\nabla h\|_{F^{-1}}}=\lim_{\epsilon\to 0}\frac{1}{\epsilon}\argmin_{d\>:\>\KL(P_{x,y}(\theta+d)\|P_{x,y}(\theta))\leq\epsilon^{2}}h(\theta+d)$,
(where we recall the notation $\tilde{\nabla}h=F^{-1}\nabla h$).
Thus the negative natural gradient is indeed the steepest descent direction in the space of distributions where distance is measured in small local neighborhoods by the KL divergence.
```

> [!notation]
> - $\rho_\theta$ — the density that the model with parameters $\theta$ assigns to an example.
> - $\tilde\nabla h$ — the natural gradient of the objective $h$: $F(\theta)^{-1}\nabla_\theta h(\theta)$.
> - $\delta$ — a change of the parameters, a vector in $\mathbb{R}^p$.
> - $r$ — the radius of the constraint on the divergence, a positive number that tends to zero.
> - $u$ — a vector in the parameter space, in the norm that the inverse Fisher defines.

## Proof

In the source, Section 6. The source applies the characterization of the steepest descent direction under a quadratic constraint, proved by Arnold et al. for a positive semi-definite curvature matrix, with the curvature matrix $\frac{1}{2}F$, and uses the expansion of [[The Fisher information matrix is the Hessian of the Kullback-Leibler divergence]] to replace the divergence by the quadratic form $\frac{1}{2}\delta^\top F\delta$.

## Remarks

- The source writes the objective as `h`, the parameter change as `d`, the constraint radius as `\epsilon` and the natural gradient as `\tilde{\nabla}h`. This note writes the change as $\delta$ and the radius as $r$.
- The statement is about a direction in the limit of an infinitesimal step. The source says that with a finite step the direction is not the steepest descent direction in the space of distributions, because a straight line in the parameter space is not a straight line in the space of distributions (Section 10).
- The result characterizes the natural gradient; it is not a statement that natural gradient descent converges, and it says nothing about the rate.
