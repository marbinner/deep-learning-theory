---
type: result
summary: On the depth-D diagonal linear network, the gradient flow interpolant minimizes an explicit penalty, which tends to the squared l2 norm at large initialization scale and to the l1 norm at small scale, whatever the depth.
rigor: proved
kind: theorem
provenance: published
source: "[[woodworth2020kernel]]"
locator: "Theorem 3"
assumes: ["[[Diagonal linear network (definition)]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Convergence to a global minimum that fits the data]]", "[[Uniform initialization of a diagonal linear network]]", "[[More parameters than samples]]"]
independent-of: [data, target]
shows: ["[[Implicit bias]]"]
models: ["[[Diagonal linear network]]"]
review: draft
---

Consider the [[diagonal linear network]] of [[woodworth2020kernel]], the depth-$D$ generalization in which every weight enters through its $D$-th power, $D \ge 3$ a positive integer, initialized at $w_+(0) = w_-(0) = \alpha \mathbf{1}$ with $\alpha > 0$, and trained on $n \ll d$ training inputs with labels by [[Gradient flow (definition)|gradient flow]] on the [[Squared loss]]. If the flow converges to an exact fit with coefficient vector $c^\infty_{\alpha,D}$, then

$$c^\infty_{\alpha,D} = \arg\min_{c} \; Q^D_\alpha(c) \quad \text{subject to} \quad X c = y ,$$

where the regularizer

$$Q^D_\alpha(c) = \alpha^D \sum_{i=1}^{d} q_D\bigl(c_i / \alpha^D\bigr)$$

is a sum of one function $q_D$ of each coefficient scaled by $\alpha^D$. The two limits are the same as at depth two: as $\alpha \to \infty$ the limit is the minimum $\ell_2$-norm interpolant, and as $\alpha \to 0$ it is the minimum $\ell_1$-norm interpolant, so the depth does not change what the two ends of the initialization scale select. What the depth changes is the shape of $q_D$, and hence how fast the transition is: at $D \ge 3$ the scale of $\alpha$ needed to approximate the $\ell_1$ solution is polynomial in the dimension, while at $D = 2$ the source proves (Lemma 2) that the scale must be exponential for $Q_\alpha$ to be proportional to the $\ell_1$ norm, which indicates it must be exponentially small to approximate the minimum $\ell_1$-norm solution for certain problems (Section 5 of the source).

> [!notation]
> - $D$ — the depth of the model: the power to which each weight is raised.
> - $\alpha$ — the scale of the initialization: both halves of the parameters start at $\alpha \mathbf{1}$.
> - $Q^D_\alpha$ — the regularizer that the gradient flow limit minimizes, at depth $D$ and scale $\alpha$.
> - $q_D$ — the coordinate function of the regularizer at depth $D$, a function of one variable.
> - $c^\infty_{\alpha,D}$ — the limit of the gradient flow at scale $\alpha$ and depth $D$, written in the coefficients of the linear predictor.

```quote
As before, this is just a linear regression model with an unconventional parametrization, equivalent to a depth-$D$ matrix factorization model with commutative measurement matrices, as studied by Arora et al. [3], or a depth-$D$ diagonal linear network. [...] For any $0<\alpha<\infty$ and $D\geq 3$, if $X\bm{\beta}_{\alpha,D}^{\infty}=y$, then [...] where $Q_{\alpha}^{D}(\bm{\beta})=\alpha^{D}\sum_{i=1}^{d}q_{D}(\bm{\beta}_{i}/\alpha^{D})$ and $q_{D}=\int h_{D}^{-1}$ is the antiderivative of the unique inverse of $h_{D}(z)=(1-z)^{-\frac{D}{D-2}}-(1+z)^{-\frac{D}{D-2}}$ on $[-1,1]$. Furthermore, $\lim_{\alpha\to 0}\bm{\beta}_{\alpha,D}^{\infty}=\bm{\beta}_{\ell_{1}}^{*}$ and $\lim_{\alpha\to\infty}\bm{\beta}_{\alpha,D}^{\infty}=\bm{\beta}_{\ell_{2}}^{*}$.
```

## Proof

In the source, Section 5, Theorem 3, proved in Appendix E: the gradient flow on the $D$-homogeneous model keeps the coefficient vector on a path determined by the Karush–Kuhn–Tucker conditions of the $Q^D_\alpha$ problem, and the two limits follow from the asymptotics of $q_D$ at zero and at infinity.

## Remarks

- The statement says nothing about the target: the theorem holds for any training inputs and labels that an exact fit reproduces, so `target` is listed under `independent-of`, as the statements of the same theorems at [[The scale of the initialization sets the implicit bias of a diagonal linear network]] and [[Factorized gradient flow converges to the minimum nuclear norm solution for commuting measurements]] do. The sparse-regression discussion of the page, where the target is a condition, cites [[sparse target coefficients]] separately.
- The theorem is stated for the uniform initialization $w_+(0) = w_-(0) = \alpha \mathbf{1}$, the condition [[Uniform initialization of a diagonal linear network]], and in the underdetermined regime $n \ll d$, which the source studies throughout (Sections 4 and 5); `initialization` and `regime` are therefore not listed under `independent-of`. [[More parameters than samples]] is the regime condition the source's $n \ll d$ implies.
- The theorem is stated for $D \ge 3$; for $D = 2$ it is [[The scale of the initialization sets the implicit bias of a diagonal linear network]], where the source also computes the penalty in closed form and quantifies how large $\alpha$ must be for each limit. The source states that the $\ell_1$ limit holds for any depth $D \ge 2$, an observation also made by Arora et al. as the source reports it.
- The source writes `β` for the coefficient vector and `N` for the sample size; this wiki writes $c^\infty_{\alpha,D}$ and $n$ ([[Notation]]). The definition of the model here is [[Diagonal linear network (definition)]], whose generalization declares the power $D$.
- The statement assumes the gradient flow converges to an exact fit, the condition [[Convergence to a global minimum that fits the data]]; it says nothing about how long the flow takes.
- The statement says what the two ends select, not how fast the transition is in practice. At $D \ge 3$ the scale of $\alpha$ needed to approximate the $\ell_1$ solution is polynomial in $d$; at $D = 2$ the source proves (Lemma 2) that the scale must be exponential for $Q_\alpha$ to be proportional to the $\ell_1$ norm, which indicates it must be exponentially small to approximate the minimum $\ell_1$-norm solution for certain problems (Sections 4 and 5 of [[woodworth2020kernel]]).
