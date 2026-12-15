---
type: result
summary: On a strongly convex smooth finite average satisfying the pointwise strong growth condition, constant-step-size SGD lowers the expected excess objective geometrically.
rigor: proved
kind: theorem
provenance: published
source: "[[schmidt2013fast]]"
locator: "Section 6"
assumes: ["[[Lipschitz gradient of the training objective]]", "[[Strong convexity of the training objective]]", "[[Uniform strong growth condition]]", "[[Stochastic gradient descent (definition)]]"]
independent-of: [data, target, architecture, initialization, regime]
shows: []
quantity: ["[[Suboptimality of an iterate]]"]
uses: []
models: []
architectures: []
review: draft
---

Let the training objective be the finite average $\mathcal{L}(\theta) = \frac{1}{n}\sum_{i=1}^{n} \ell_i(\theta)$ of differentiable per-example losses. Suppose that $\mathcal{L}$ has a $U$-Lipschitz gradient ([[Lipschitz gradient of the training objective]]), is $\mu$-strongly convex ([[Strong convexity of the training objective]]), and satisfies the [[Uniform strong growth condition]] with constant $\kappa$. Run [[Stochastic gradient descent (definition)|stochastic gradient descent]] from any $\theta_0$, each step drawing an index $i_t$ uniformly from $\{1,\dots,n\}$ and using the constant step size $\eta = 1/(U\kappa^2)$. Then, for every $k \ge 0$,

$$\mathbb{E}\bigl[\mathcal{L}(\theta_k)\bigr] - \mathcal{L}(\theta^\star) \le \left(1 - \frac{\mu}{U\kappa^2}\right)^{k} \bigl(\mathcal{L}(\theta_0) - \mathcal{L}(\theta^\star)\bigr),$$

where $\theta^\star$ is the unique minimizer of $\mathcal{L}$ and the expectation is over the drawn indices. The excess objective therefore falls by the factor $1 - \mu/(U\kappa^2)$ at every step.

```quote
## 6 Linear Convergence for Strongly Convex Objectives

We now use the bound (12) to show that, for strongly convex functions, constant step sizes satisfying (13) lead to an expected linear convergence rate. First, use $x=x_{k}$ in (4) and minimize both sides of (4) with respect to $y$ to obtain

$$f(x^{*})\geq f(x_{k})-\frac{1}{2\mu}||f^{\prime}(x_{k})||^{2},$$

where $x^{*}$ is the minimizer of $f$. Subsequently, we have

$$-||f^{\prime}(x_{k})||^{2}\leq-2\mu(f(x_{k})-f(x^{*})).$$

Now use this in (12) and assume the step sizes satisfy (13) to get

$$\mathbb{E}[f(x_{k+1})]\leq f(x_{k})-2\mu\alpha(1-\frac{\alpha LB^{2}}{2})[f(x_{k})-f(x^{*})].$$

We now subtract $f(x^{*})$ from both sides and take the expectation with respect to the sequence $\{e_{0},e_{1},\dots,e_{k-1}\}$ to obtain

$\displaystyle\mathbb{E}[f(x_{k+1})]-f(x^{*})$
$\displaystyle\leq\mathbb{E}[f(x_{k})]-f(x^{*})-2\mu\alpha(1-\frac{\alpha LB^{2}}{2})[\mathbb{E}[f(x_{k})]-f(x^{*})]$

$\displaystyle=\left(1-2\mu\alpha(1-\frac{\alpha LB^{2}}{2})\right)[\mathbb{E}[f(x_{k})]-f(x^{*})].$

Applying this recursively we have

$$\mathbb{E}[f(x_{k})]-f(x^{*})\leq\rho^{k}[f(x_{0})-f(x^{*})],$$

for some $\rho<1$. Thus, the difference between the expected function value $\mathbb{E}[f(x_{k})]$ and the optimal function value $f(x^{*})$ decreases geometrically in the iteration number $k$.

In the particular case of $\alpha=\frac{1}{LB^{2}}$, this expression simplifies to

$$\mathbb{E}[f(x_{k})]-f(x^{*})\leq\left(1-\frac{\mu}{LB^{2}}\right)^{k}[f(x_{0})-f(x^{*})],$$

and thus the method approaches the $(1-\mu/L)^{k}$ rate of the deterministic method with a step size of $1/L$ (see Luenberger and Ye, 2008, §8.6) as $B$ approaches one.
```

## Proof

The source proves this in Section 6. The bound (10) of Section 3 controls the squared gradient error by $(\kappa^2 - 1)\lVert \nabla_\theta \mathcal{L} \rVert^2$; the expected descent inequality (12) then gives a decrease proportional to the squared gradient whenever $0 < \eta < 2/(U\kappa^2)$. Strong convexity bounds the squared gradient below by twice $\mu$ times the excess objective, and at $\eta = 1/(U\kappa^2)$ the recursion becomes the geometric factor stated above.

## Remarks

- The source writes the objective as `f`, the parameters as `x_k`, the minimizer as `x^*`, the step size as `\alpha`, the smoothness and strong-convexity constants as `L` and `\mu`, and the growth constant as `B`; the wiki writes $\mathcal{L}$, $\theta_k$, $\theta^\star$, $\eta$, $U$, $\mu$ and $\kappa$.
- The result is in expectation over the single example drawn at each step. It uses the pointwise growth condition of [[schmidt2013fast]], which implies the mean-square condition with constant $\kappa^2$.
- The factor $1 - \mu/(U\kappa^2)$ approaches the deterministic factor $1 - \mu/U$ as $\kappa$ approaches one; the source says the condition is strong and not satisfied in most applications.
