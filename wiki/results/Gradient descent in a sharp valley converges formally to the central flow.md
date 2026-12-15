---
type: result
summary: In a perturbative sharp valley, a formal multiple-scales derivation makes the central flow the slow-timescale limit of gradient descent with a vanishing perturbation.
rigor: heuristic
provenance: published
source: "[[berthier2026multiple]]"
locator: "Result 3.2"
assumes: ["[[Sharp valley loss with a vanishing perturbation]]", "[[The limiting rescaled gradient descent trajectory stays in the stable valley]]", "[[Gradient descent (definition)]]"]
independent-of: [data, target, architecture, initialization, regime]
about: ["[[Central flow]]"]
uses: ["[[Central flow of gradient descent]]"]
review: draft
---

Let the loss $f$ satisfy [[Sharp valley loss with a vanishing perturbation]], let $\eta>0$ be the learning rate, and let $\tilde\theta_t=(\tilde\xi_t,\tilde\zeta_t)$ be the limit of the rescaled iterates of [[Gradient descent (definition)|gradient descent]] as $\varepsilon\to0$ under [[The limiting rescaled gradient descent trajectory stays in the stable valley|the assumption that the limit lies in the stable valley]]. Then the leading-order slow-timescale dynamics is the gradient flow of $h$ constrained to the stable valley $\mathcal{M}_{\mathrm{S}}$: there exists a positive semidefinite symmetric operator $C(t)$ on $\mathcal{U}$ such that

$$\frac{\mathrm{d}\tilde\zeta_t}{\mathrm{d}t}=-\eta\left[\nabla_\zeta h(0,\tilde\zeta_t)+\frac{1}{2}\nabla_\zeta\langle Q(0,\tilde\zeta_t),C(t)\rangle\right],$$

with $\langle C(t),2I-\eta Q(0,\tilde\zeta_t)\rangle=0$ for all $t$. This is the [[Central flow of gradient descent|central flow]] of $h$ on the stable valley. The derivation uses the method of multiple scales and is formal, not a rigorous proof: the source says its results should be read as conjectures with strong supporting evidence.

> [!notation]
> - $C(t)$ — the positive semidefinite symmetric operator on $\mathcal{U}$ that is the Lagrange multiplier of the stability constraint.

```quote
We no longer assume that $X$ is of dimension $1$. Further, assume that as $\varepsilon\to 0$, the rescaled iterates $z(t_{3})=(x(t_{3}),y(t_{3}))$ converge to some function $z_{0}(t_{3})=(x_{0}(t_{3}),y_{0}(t_{3}))$. Moreover, assume that $z_{0}$ remains in the stable valley $V_{\mathrm{S}}$, i.e., $x_{0}=0$ and $\eta S(0,y_{0})\preccurlyeq 2\Id_{X}$.

Then $z_{0}$ follows the gradient flow of $h$ constrained to the stable valley $V_{\mathrm{S}}$, i.e., there exists $\Sigma=\Sigma(t_{3})\in\Sym_{+}X$ such that

$\displaystyle\partial_{t_{3}}y_{0}$ $\displaystyle=-\eta\left[\nabla_{y}h(0,y_{0})+\frac{1}{2}D_{y}S(0,y_{0})^{*}[\Sigma]\right]\,,$

where for all $t_{3}$, $\langle\Sigma(t_{3}),2\Id_{X}-\eta S(0,y_{0}(t_{3}))\rangle=0$.
```

## Derivation

The source writes the parameter as code `z=(x,y)` in orthogonal subspaces `X` and `Y`, puts the loss as code `f=g+\varepsilon h`, and expands the gradient descent update in powers of $\varepsilon$ with three timescales: the iteration count $t_1=k$, the intermediate scale $t_2=\varepsilon^{1/2}k$, and the slow scale $t_3=\varepsilon k$. The method of multiple scales matches terms of each order and removes secular terms; at order $\varepsilon$ it gives the constrained gradient flow above for the slow component (Sections 4.2 and 6, Appendix C). The method assumes, rather than proves, convergence of the rescaled iterates and that the limit stays in the stable valley.

## Remarks

- The source writes the parameter space as `Z=X\oplus Y`, the components as `x` and `y`, the valley as `V`, the perturbation as `h`, the small parameter as `\varepsilon`, the sub-Hessian as `S(x,y)`, and the multiplier as `\Sigma(t_3)`. The wiki writes $\mathcal{Z}=\mathcal{U}\oplus\mathcal{W}$, $\theta=(\xi,\zeta)$, $\mathcal{M}$, $Q$, and $C(t)$ to avoid the wiki's symbols for the input matrix, the training sample, the sharpness and the input covariance.
- The source states the result as Result 3.2 for $X$ of arbitrary codimension; Result 3.1 is the codimension-one case, and Result 6.1 adds the next-order self-stabilization system.
- The source says the valley structure is a modeling assumption and that why training losses have it remains largely open (Section 8).
