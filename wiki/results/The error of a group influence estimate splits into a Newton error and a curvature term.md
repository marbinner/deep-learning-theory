---
type: result
summary: For a regularized convex objective, the Newton-influence error splits into a matrix term governed by the removed group's Hessian and a curvature term of the measurement.
rigor: proved
kind: proposition
provenance: published
source: "[[koh2019accuracy]]"
locator: "Section 4.2, Proposition 2"
assumes: ["[[Convex twice differentiable loss with Lipschitz Hessian]]", "[[Measurement function with bounded gradient and third derivative]]", "[[Exact minimizer of the training objective]]"]
independent-of: [data, target, architecture, initialization, regime]
uses: ["[[Effect of removing a group of training examples]]"]
quantity: ["[[Effect of removing a group of training examples]]"]
about: ["[[Influence functions and data attribution]]", "[[Sign of an influence estimate]]"]
review: draft
---

Let $\mathcal{L}$ be the training objective of a model whose per-example loss satisfies [[Convex twice differentiable loss with Lipschitz Hessian]] with penalty strength $\lambda>0$, and let $\hat\theta$ be its [[Exact minimizer of the training objective|exact minimizer]]. Let $J$ be a group of training examples, let $u\in[0,1]$ be the fraction of the weight of its examples removed, and let $\hat\theta_J(u)$ be the minimizer of the weighted objective

$$\mathcal{L}_J(u;\theta)=\frac1n\sum_{i=1}^n \bigl(1-u\,\mathbf{1}\{i\in J\}\bigr)\ell\bigl(f(x_i;\theta),y_i\bigr)+\frac{\lambda}{2}\lVert\theta\rVert^2 .$$

Let $s$ be a scalar measurement of the parameters that is $C_f$-Lipschitz and whose third derivative exists and is bounded in norm ([[Measurement function with bounded gradient and third derivative]]), and let $q_J(u)=s(\hat\theta_J(u))$ be the [[Effect of removing a group of training examples|effect of removing the group]] as a function of the removed fraction. Write

$$H=\nabla_\theta^2\mathcal{L}(\hat\theta),\qquad M_J(u)=\nabla_\theta^2\mathcal{L}_J(u;\hat\theta),\qquad g_J=\frac1n\sum_{i\in J}\nabla_\theta\ell\bigl(f(x_i;\hat\theta),y_i\bigr),$$

and let $\hat\theta^{\mathrm{Nt}}_J=\hat\theta+M_J(1)^{-1}g_J$ be the one-step Newton step for removing the group. Then the Newton-influence error is

$$q_J^{\mathrm{Nt}}-q_J'(0)=\nabla_\theta s(\hat\theta)^\top H^{-1/2}D_JH^{-1/2}g_J+\frac12\bigl(\hat\theta^{\mathrm{Nt}}_J-\hat\theta\bigr)^\top\nabla_\theta^2s(\hat\theta)\bigl(\hat\theta^{\mathrm{Nt}}_J-\hat\theta\bigr)+E_J,$$

where $q_J^{\mathrm{Nt}}=s(\hat\theta^{\mathrm{Nt}}_J)-s(\hat\theta)$, $D_J=\bigl(I-H^{-1/2}\bigl(H-M_J(1)\bigr)H^{-1/2}\bigr)^{-1}-I$, and $E_J$ is the remainder from third and higher derivatives of $s$. The eigenvalues of $D_J$ lie between zero and the largest eigenvalue of the average Hessian of the unregularized loss at $\hat\theta$ divided by $\lambda$.

```quote
Under the assumptions of Proposition 1 and the additional assumption that the third derivative of $f(\theta)$ exists and is bounded in norm by $C_{f,3}$, the Newton-influence error $\mathrm{Err}_{\mathrm{Nt\text{-}inf}}(w)$ is

$\displaystyle\mathrm{Err}_{\mathrm{Nt\text{-}inf}}(w)$ $\displaystyle=\nabla_{\theta}f(\hat{\theta}(\mathbf{1}))^{\top}H_{\lambda,\mathbf{1}}^{-\frac{1}{2}}D(w)H_{\lambda,\mathbf{1}}^{-\frac{1}{2}}g_{\mathbf{1}}(w)\ +\ \underbrace{\frac{1}{2}\Delta\theta_{\mathrm{Nt}}(w)^{\top}\nabla_{\theta}^{2}f(\hat{\theta}(\mathbf{1}))\Delta\theta_{\mathrm{Nt}}(w)+\mathrm{Err}_{f,3}(w),}_{\text{
Error from curvature of \(f(\cdot)\)
}}$

with $D(w)\stackrel{{\scriptstyle\rm def}}{{=}}\bigl(I-H_{\lambda,\mathbf{1}}^{-\frac{1}{2}}H_{\mathbf{1}}(w)H_{\lambda,\mathbf{1}}^{-\frac{1}{2}}\bigr)^{-1}-I$ and $H_{\mathbf{1}}(w)\stackrel{{\scriptstyle\rm def}}{{=}}\sum_{i=1}^{n}w_{i}\nabla_{\theta}^{2}\ell(x_{i},y_{i};\hat{\theta}(\mathbf{1}))$. The error matrix $D(w)$ has eigenvalues between 0 and $\frac{\sigma_{\mathrm{max}}}{\lambda}$, where $\sigma_{\mathrm{max}}$ is the largest eigenvalue of $H_{\mathbf{1}}$. The residual term $\mathrm{Err}_{f,3}(w)$ captures the error due to third-order derivatives of $f(\cdot)$ and is bounded by $\left\lvert\mathrm{Err}_{f,3}(w)\right\rvert\leq{\|w\|_{1}^{3}C_{f,3}C_{\ell}^{3}}/{6(\sigma_{\mathrm{min}}+\lambda)^{3}}$.
```

> [!notation]
> - $M_J(u)$ — the Hessian of the weighted training objective at the fitted parameters.
> - $g_J$ — the average gradient of the loss on the group at the fitted parameters.
> - $D_J$ — the error matrix of the one-step Newton step.
> - $E_J$ — the remainder of the Newton-influence error from third and higher derivatives of the measurement.

## Proof

The source proves the identity in Appendix E.4 by expanding the measurement in a second-order Taylor series around the fitted parameters and rewriting the difference of the weighted and full Hessians through the matrix $D_J$. It bounds the eigenvalue ratio of the error matrix in Lemma 1 and bounds the third-order remainder using the bounded third derivative of the measurement function and the largest norm of a training example's loss gradient at the fitted parameters.

## Remarks

- The source writes its objective as a sum over the examples and its penalty as $\lambda/2$; this note divides both by $n$, so the penalty strength $\lambda$ here is the source's penalty divided by $n$.
- The source's evaluation function `f` is the measurement $s$ here, its subset weight `w` is here the indicator of $J$ scaled by $u$, and its Newton approximation `\mathcal{I}^{\mathrm{Nt}}_f(w)` is $q_J^{\mathrm{Nt}}$. The source's matrix $H_{\mathbf{1}}(w)$, the sum of the removed examples' loss Hessians, is the average $H-M_J(1)$ here, and its regularized full Hessian $H_{\lambda,\mathbf{1}}$ is $H$ here.
- The error is about the one-step Newton approximation, not about the actual effect. The gap between the actual effect and the Newton approximation is bounded separately by Proposition 1 of the source.
- On [[Sign of an influence estimate]]: For a [[Convex twice differentiable loss with Lipschitz Hessian|convex, twice differentiable loss with Lipschitz Hessian]] with ridge penalty strength $\lambda>0$ and an [[Exact minimizer of the training objective|exact minimizer]], this identity bounds the gap between the first-order estimate $q_J'(0)$ and the one-step Newton estimate $q_J^{\mathrm{Nt}}$ of removing the group $J$: its first term is bounded by the product of $\lVert\nabla_\theta s(\hat\theta)\rVert$ and $\lVert H^{-1/2}g_J\rVert$ with the largest eigenvalue of $D_J$, which the source bounds by the ratio of the largest eigenvalue of the average Hessian of the unregularized loss at $\hat\theta$ to $\lambda$, and the curvature term and $E_J$ keep the signs their derivatives give them. On the question of certifying a sign, the identity bounds what an answer can be — the gap between the two estimates is controlled by the removed group's Hessian and the curvature of $s$ — and it rules out reading the sign of the estimate as the sign of the effect without extra conditions: the source shows for a convex objective and the test prediction as the measurement that $q_J'(0)$ can vanish while the Newton estimate is large and can have the opposite sign (Corollary 1 and Figure 5-Left).
