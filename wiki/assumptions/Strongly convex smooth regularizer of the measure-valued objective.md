---
type: assumption
summary: The regularizer of the measure-valued objective is twice differentiable and convex, with a Hessian between two positive constants, a quadratic gradient growth, a quadratic upper bound and zero gradient at the origin.
axis: objective
source: "[[suzuki2023convergence]]"
locator: "Section 3, Assumption 1"
review: draft
---

Let $G$ be a measure-valued objective on probability distributions on $\mathbb{R}^D$, written as the sum of a loss term $U_{\mathrm{loss}}$ and a regularizer $r$ of the particle parameter, $G=U_{\mathrm{loss}}+r$. The condition holds if the loss term is convex on the distributions and admits a first variation, and there are constants $\lambda_1,\lambda_2>0$ and $c_r>0$ such that the regularizer $r$ satisfies

$$\lambda_1 I\preceq\nabla^2 r(\theta)\preceq\lambda_2 I,\qquad \theta^\top\nabla r(\theta)\ge\lambda_1\lVert\theta\rVert^2,\qquad 0\le r(\theta)\le\lambda_2(c_r+\lVert\theta\rVert^2),\qquad \nabla r(0)=0$$

for every particle parameter $\theta\in\mathbb{R}^D$. The first bound makes $r$ $\lambda_1$-strongly convex and $\lambda_2$-smooth; the second and third bounds tie the size of $r$ and of its gradient to $\lVert\theta\rVert^2$; the last normalizes $r$ at the origin.

```quote
#### Assumption 1 .

The loss function $U$ and the regularization term $r$ are convex. Specifically,

- 1.

$U:{\mathcal{P}}\to\mathbb{R}$ is a convex functional on ${\mathcal{P}}$, that is,
$U(\theta\mu+(1-\theta)\nu)\leq\theta U(\mu)+(1-\theta)U(\nu)$ for any $\theta\in[0,1]$ and $\mu,\nu\in{\mathcal{P}}$.
Moreover, $U$ admits a first-variation at any $\mu\in{\mathcal{P}}_{2}$.

- 2.

$r(\cdot)$ is twice differentiable and convex, and there exist
constants $\lambda_{1},\lambda_{2}>0$ and $c_{r}>0$ such that $\lambda_{1}I\preceq\nabla\nabla^{\top}r(x)\preceq\lambda_{2}I$,
$x^{\top}\nabla r(x)\ge\lambda_{1}\|x\|^{2}$,
and $0\leq r(x)\leq\lambda_{2}(c_{r}+\|x\|^{2})$ for any $x\in\mathbb{R}^{d}$,
and $\nabla r(0)=0$.
```

> [!notation]
> - $G$ — the measure-valued objective.
> - $D$ — the dimension of the parameter space of one particle.
> - $U_{\mathrm{loss}}$ — the loss term of the measure-valued objective $G=U_{\mathrm{loss}}+r$; the source writes it `U`.
> - $r$ — the regularizer of $G$, a function of the particle parameter.
> - $\lambda_1$, $\lambda_2$ — the lower and the upper curvature bounds of the regularizer: the constants of its strong convexity and smoothness. They are not the strength of the penalty of the wiki registry, which is $\lambda$; the source writes both as `\lambda`, the two curvatures with subscripts.
> - $c_r$ — the constant of the quadratic upper bound on the regularizer; its subscript marks it as the constant of $r$.

## Remarks

- The source states the convexity of the loss term and the conditions on the regularizer together in Assumption 1, writing the loss term as `U` and the parameter as `x`; this note keeps both because the two curvatures of $r$ enter the rates of [[suzuki2023convergence]] together — the step-size bound `\eta\le\lambda_1/(4\lambda_2)` and the constants `\bar\Lambda`, `\bar R` and `C_\lambda` of its Theorems 2 to 4 — and the convexity of the loss term is the convexity of [[Convex measure-valued objective with smooth first variation]] restricted to the loss term. The first-variation clause is covered by the smoothness of that note; what is new is the quantitative control of $r$.
- The regularizer of the two-layer risk on this wiki, $\frac{\lambda}{2}\lVert\theta\rVert^2$ ([[Weight decay on the neuron parameters]]), meets the condition with $\lambda_1=\lambda_2=\lambda$ and $c_r=0$; the lower bound on the log-Sobolev constant of [[A strongly convex regularizer gives an explicit log-Sobolev constant for the proximal Gibbs measures]] is stated under the same curvature bounds on $r$.
- The source notes that Remark 1 of its Section 2.1 adds such regularizers to the examples of MFLD "to establish the convergence rate of MFLD, in exchange for a slight optimization bias", and that the added regularizations often have a statistical benefit through smoothing.