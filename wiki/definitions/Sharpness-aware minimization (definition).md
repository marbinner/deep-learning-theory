---
type: definition
kind: procedure
aliases: [SAM (definition)]
summary: The training procedure that at every step perturbs the parameters to the point of the neighbourhood where the training loss is largest and takes the step against the gradient of the loss there.
axis: algorithm
source: "[[foret2021sharpness]]"
locator: "Equations (1) and (3), Algorithm 1"
uses: ["[[Stochastic gradient descent (definition)]]"]
review: draft
---

**Sharpness-aware minimization** (SAM) selects the parameters by minimizing the largest value of the training loss over a neighbourhood of them, plus a quadratic penalty on their magnitude:

$$\min_\theta \; \hat R_{\mathrm{SAM}}(\theta) + \lambda \lVert \theta \rVert^2 , \qquad \hat R_{\mathrm{SAM}}(\theta) := \max_{\lVert \delta \rVert_r \le \rho} \hat R(\theta + \delta),$$

where $\hat R$ is the empirical risk on the training sample, $\rho \ge 0$ is the neighbourhood size and $\lambda$ the strength of the penalty. The neighborhood loss sharpness of the sample is $\max_\delta \hat R(\theta + \delta) - \hat R(\theta)$, so the objective is the training loss plus the largest increase of the loss over the neighbourhood around it; the paper keeps the second term of its generalization bound as the quadratic penalty $\lambda \lVert \theta \rVert^2$.

The inner maximum is approximated by a first-order Taylor expansion of the loss around $\theta$; its maximizer is the gradient rescaled to the radius $\rho$ of the ball of the $r$-norm,

$$\hat\delta(\theta) = \rho \, \operatorname{sgn}\bigl(\nabla_\theta \hat R(\theta)\bigr) \, \bigl|\nabla_\theta \hat R(\theta)\bigr|^{s-1} \big/\bigl(\lVert \nabla_\theta \hat R(\theta) \rVert_s^s\bigr)^{1/r} , \qquad \frac{1}{r} + \frac{1}{s} = 1 ,$$

and differentiating through the inner maximization and dropping the second-order terms gives the gradient approximation

$$\nabla_\theta \hat R_{\mathrm{SAM}}(\theta) \approx \nabla_\theta \hat R\bigl(\theta + \hat\delta(\theta)\bigr).$$

The algorithm runs a base optimizer on this objective. With stochastic gradient descent it alternates two steps at every iteration: it computes the gradient of the loss on a batch at the current parameters, moves one step of that gradient to the perturbed point $\theta + \hat\delta(\theta)$, computes the gradient of the batch loss at that point, and takes the update step against it, returning to $\theta$ at the next iteration. The paper writes the loss of the whole training set as `L_S` and its per-example loss as `l`, the parameters as `w` rather than $\theta$, the perturbation as `ε` rather than $\delta$, and the $r$-norm ball of radius $\rho$ as `‖ε‖_p ≤ ρ`; the exponent $s$ is the conjugate exponent of $r$.

> [!notation]
> - $\hat R_{\mathrm{SAM}}$ — the sharpness-aware training objective: the maximum of the empirical risk over the neighbourhood of radius $\rho$.
> - $\delta$ — a perturbation of the parameters, a vector in parameter space.
> - $\rho$ — the radius of the neighbourhood over which the training loss is maximised, and the standard deviation of the Gaussian perturbation.
> - $r$ — the norm of the neighbourhood ball: the loss is maximized over all $\delta$ with $\lVert \delta \rVert_r \le \rho$.
> - $s$ — the conjugate exponent of $r$, given by $1/r + 1/s = 1$; the dual-norm problem takes the gradient in the $s$-norm.
> - $\operatorname{sgn}$ — the sign of a vector, taken entrywise.

```quote
Thus, inspired by the terms from the bound, we propose to select parameter values by solving the following Sharpness-Aware Minimization (SAM) problem: [...] where $\rho\geq 0$ is a hyperparameter and $p\in[1,\infty]$ [...] In order to minimize $L^{SAM}_{\mathcal{S}}(\bm{w})$, we derive an efficient and effective approximation to $\nabla_{\bm{w}}L^{SAM}_{\mathcal{S}}(\bm{w})$ by differentiating through the inner maximization, which in turn enables us to apply stochastic gradient descent directly to the SAM objective. [...] obtaining our final gradient approximation: [...] As shown by the results in Section 3, this approximation (without the second-order terms) yields an effective algorithm.
```

## Remarks

- For $r = 2$ the perturbation is the gradient rescaled to length $\rho$, which the paper describes as "simply rescaling the gradient such that its norm is $\rho$"; for $r = \infty$ it is $\rho$ times the sign of the gradient. The paper derives its generalization bound for $r = 2$ and reports that $r = 2$ gave the best accuracy on the one example it compared.
- The gradient of the exact objective depends on the Hessian of the loss only through Hessian-vector products, which can be computed without materializing the Hessian; the algorithm drops these second-order terms. The paper reports that on the one example it tested, keeping them gave a lower training-cosine similarity near convergence and a higher test error.
- The objective is a worst-case over a ball of the training loss; it is not the Hessian sharpness of [[Sharpness (definition)]], and the two need not rank minima alike.
- The bound that motivates the objective, [[A generalization bound bounds the test loss by the neighbourhood training loss]], bounds the population loss of a single parameter vector by the maximum training loss over a neighbourhood of it plus a term in $\lVert\theta\rVert^2/\rho^2$; it makes no claim about how the parameters were found.