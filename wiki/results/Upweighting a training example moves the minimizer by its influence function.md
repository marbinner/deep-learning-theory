---
type: result
summary: Under a twice differentiable, strongly convex training objective, upweighting one training example moves the minimizer at the rate minus the inverse Hessian times the gradient of that example.
rigor: heuristic
provenance: published
source: "[[koh2017understanding]]"
locator: "Equation (1); Appendix A"
assumes: ["[[Exact minimizer of the training objective]]", "[[The training objective is twice continuously differentiable]]", "[[Strong convexity of the training objective]]"]
independent-of: [data, target, architecture, initialization, regime]
quantity: ["[[Influence of a training example on the parameters]]"]
review: draft
---

Let the training objective $\mathcal{L}$ be [[The training objective is twice continuously differentiable|twice continuously differentiable]] and [[Strong convexity of the training objective|strongly convex]], let $\hat\theta$ be its [[Exact minimizer of the training objective|minimizer]], and let $z=(x,y)$ be a training example. Write $\hat\theta_\varepsilon$ for the minimizer of the objective $\mathcal{L}_\varepsilon$ in which $z$ is upweighted by $\varepsilon$. Then the [[Influence of a training example on the parameters|influence]] of $z$, the derivative of the minimizer with respect to the upweighting at zero, is

$$\mathcal{I}(z) = -H_{\hat\theta}^{-1}\,\nabla_\theta \ell\bigl(f(x;\hat\theta), y\bigr),$$

where

$$H_{\hat\theta} = \frac{1}{n}\sum_{i=1}^{n}\nabla_\theta^2 \ell\bigl(f(x_i;\hat\theta), y_i\bigr)$$

is the Hessian of the training objective at $\hat\theta$.

```quote
Since $\hat{\theta}$ minimizes $R$, we have $\nabla R(\hat{\theta})=0$.
Dropping $o(\epsilon)$ terms, we have

$\displaystyle\Delta_{\epsilon}\approx$
$\displaystyle-\nabla^{2}R(\hat{\theta})^{-1}\nabla L(z,\hat{\theta})\epsilon.$

(13)

Combining with (7) and (9),
we conclude that:

$\displaystyle\frac{d\hat{\theta}_{\epsilon,z}}{d\epsilon}\Bigr|_{\begin{subarray}{c}\epsilon=0\end{subarray}}$
$\displaystyle=-H_{\hat{\theta}}^{-1}\nabla L(z,\hat{\theta})$

(14)

$\displaystyle\stackrel{{\scriptstyle\rm def}}{{=}}\mathcal{I}_{\text{up,params}}(z).$
```

## Derivation

The source derives it in Appendix A by expanding the first-order optimality condition of the upweighted objective to first order in the parameter change $\hat\theta_\varepsilon - \hat\theta$. That condition is $\nabla_\theta \mathcal{L}(\hat\theta_\varepsilon) + \varepsilon\,\nabla_\theta \ell\bigl(f(x;\hat\theta_\varepsilon), y\bigr) = 0$, and the expansion with $\nabla_\theta \mathcal{L}(\hat\theta) = 0$ gives Equation (13),

$$\hat\theta_\varepsilon - \hat\theta \approx -\,\varepsilon\, H_{\hat\theta}^{-1}\,\nabla_\theta \ell\bigl(f(x;\hat\theta), y\bigr);$$

dividing by $\varepsilon$ and taking $\varepsilon \to 0$ gives Equation (14) and the formula above. The expansion drops terms of order $\varepsilon$ and of order $\lVert \hat\theta_\varepsilon - \hat\theta \rVert$. The source says of this derivation that it "is based on asymptotic arguments and is not fully rigorous", and points to van der Vaart (1998) for a thorough treatment (Appendix A).

## Remarks

- The source folds any regularization term into the loss $L$ and assumes the resulting empirical risk is twice differentiable and strictly convex with a positive-definite Hessian (Section 2); Appendix A states the convexity as strong convexity. This note states the conditions as the two separate assumptions the wiki has for them.
- The source writes the minimizer of the upweighted objective as `\hat{\theta}_{\epsilon,z}` and the objective as `R(\theta)`; this wiki writes $\hat\theta_\varepsilon$ and $\mathcal{L}$.
- The result is about the minimizer. It says nothing about the iterates of an optimizer that reaches one, and nothing about a model whose objective is not convex.
- The derivation assumes that $\hat\theta_\varepsilon$ is differentiable in $\varepsilon$ at zero. The source does not establish that differentiability; its result is the asymptotic expansion of Appendix A, which is why it calls the derivation "not fully rigorous".