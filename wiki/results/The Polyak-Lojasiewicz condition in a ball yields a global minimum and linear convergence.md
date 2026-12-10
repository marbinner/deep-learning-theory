---
type: result
summary: If the squared loss satisfies the Polyak–Łojasiewicz inequality in a ball of radius twice the Lipschitz constant times the initial residual over the constant, then a global minimizer lies there and gradient descent reaches one linearly.
rigor: proved
kind: theorem
provenance: published
source: "[[liu2022loss]]"
locator: "Theorem 6"
assumes: ["[[Squared loss]]", "[[Polyak-Lojasiewicz condition (definition)]]", "[[Lipschitz and smooth model map]]", "[[Gradient descent (definition)]]"]
independent-of: [data, target, initialization, regime]
review: draft
---

Let the map $F$ from the parameters to the outputs of the model on the $n$ training inputs satisfy [[Lipschitz and smooth model map]], with constants $\mathrm{Lip}(F)$ and $\beta$, and let the [[Squared loss|squared loss]] be $\mathcal{L}(\theta) = \frac{1}{2} \lVert F(\theta) - y \rVert^2$ for a vector $y$ of labels. Suppose the loss satisfies the [[Polyak-Lojasiewicz condition (definition)|Polyak–Łojasiewicz inequality]] with constant $\mu$ on the ball of radius

$$r = \frac{2 \, \mathrm{Lip}(F) \, \lVert F(\theta_0) - y \rVert}{\mu}$$

around the initial parameters $\theta_0$. Then a global minimizer $\theta^\star$ of the loss lies in that ball, with $F(\theta^\star) = y$, and [[Gradient descent (definition)|gradient descent]] from $\theta_0$ with any step size $\eta \le 1 / \bigl( \mathrm{Lip}(F)^2 + \beta \lVert F(\theta_0) - y \rVert \bigr)$ converges to one, with

$$\mathcal{L}(\theta_t) \le (1 - \eta\mu)^t \, \mathcal{L}(\theta_0)$$

for every $t \ge 0$.

```quote
Suppose the system ${\mathcal{F}}$ is $L_{\mathcal{F}}$-Lipschitz continuous and $\beta_{\mathcal{F}}$-smooth. If the square loss ${\mathcal{L}}({\mathbf{w}})$ satisfies the $\mu$-PL∗ condition in the ball $B({\mathbf{w}}_{0},R):=\{{\mathbf{w}}\in\mathbb{R}^{m}:\|{\mathbf{w}}-{\mathbf{w}}_{0}\|\leq R\}$ with $R=\frac{2L_{\mathcal{F}}\|{\mathcal{F}}({\mathbf{w}}_{0})-{\mathbf{y}}\|}{\mu}$. Then we have the following: (a) Existence of a solution: There exists a solution (global minimizer of ${\mathcal{L}}$) ${\mathbf{w}}^{*}\in B({\mathbf{w}}_{0},R)$, such that ${\mathcal{F}}({\mathbf{w}}^{*})={\mathbf{y}}$. (b) Convergence of GD: Gradient descent with a step size $\eta\leq 1/(L_{\mathcal{F}}^{2}+\beta_{\mathcal{F}}\|{\mathcal{F}}({\mathbf{w}}_{0})-{\mathbf{y}}\|)$ converges to a global solution in $B({\mathbf{w}}_{0},R)$, with an exponential (a.k.a. linear) convergence rate: $${\mathcal{L}}({\mathbf{w}}_{t})\leq\left(1-{\kappa_{{\mathcal{F}}}^{-1}(B({\mathbf{w}}_{0},R))}\right)^{t}{\mathcal{L}}({\mathbf{w}}_{0}).$$ (26) where the condition number $\kappa_{{\mathcal{F}}}(B({\mathbf{w}}_{0},R))=\frac{1}{\eta\mu}$.
```

> [!notation]
> - $r$ — the radius of the ball around the initialization in which the inequality holds.

## Proof

The source proves it in Appendix F by induction on the step. At each step the loss falls by the factor $1 - \eta\mu$: smoothness of the loss bounds its decrease by $-\eta\lVert \nabla_\theta \mathcal{L}(\theta_t) \rVert^2/2$, and the inequality bounds that by $-\eta\mu\mathcal{L}(\theta_t)$. The same induction shows that the sum of the steps stays within the radius $r$, which is where the two constants enter. The loss therefore tends to zero, and its limit, in the closed ball, is a global minimizer. The source proves a similar statement for a general loss, with the radius set by the initial loss rather than the residual and a step size bounded by the Hessian of the loss, as its Theorem 14.

## Remarks

- The source writes the map `F` in calligraphic type, the parameters `w`, the initialization `w_0`, the labels `y`, the radius `R` and the condition number `κ_F`; the wiki writes $F$, $\theta$, $\theta_0$, $y$ and $r$.
- The source's inequality is $\lVert \nabla \mathcal{L} \rVert^2 \ge \mu \mathcal{L}$, with a constant twice the wiki's. In its notation the radius is $2\,\mathrm{Lip}(F)\lVert F(\theta_0)-y\rVert/\mu$ and the rate is $(1-\eta\mu)^t$; translated to the wiki's constant, the printed radius is half of $r$ and the printed rate is $(1-2\eta\mu)^t$. The first inequality of Eq. (57) bounds the decrease by $-\eta\lVert \nabla \mathcal{L} \rVert^2/2$, which with the source's Definition 3 gives $1-\eta\mu/2$ in its notation — the factor $1-\eta\mu$ here; the second inequality of Eq. (57) and Eq. (58) take the further step to $1-\eta\mu$, which needs twice the constant of Definition 3. The path bound of Eq. (61) with the factor written here gives $r$.
- The radius is not a free parameter: it is the distance that the iterates can cover before the loss falls to zero, twice the Lipschitz constant times the initial residual, divided by the constant of the inequality. The source notes that it is at least of order one, since no solution can lie closer to the initialization than the residual divided by the Lipschitz constant.
- The conclusion includes the existence of a global minimum in the ball, which the source presents as what the inequality gives beyond the convergence of a descent method: with the condition in a ball of that radius, both the existence of a solution and the rate follow from it.
- The theorem is stated for any map that satisfies the two conditions, so it holds for any data and any initialization; the paper applies it to wide networks in its Theorem 8.
