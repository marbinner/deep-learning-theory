---
type: result
summary: If the objective has a Lipschitz gradient and satisfies the Polyak–Łojasiewicz inequality, gradient descent with step size one over the Lipschitz constant lowers the excess loss by a fixed factor at every step.
rigor: proved
kind: theorem
provenance: published
source: "[[karimi2016linear]]"
locator: "Theorem 2.1"
assumes: ["[[Polyak-Lojasiewicz condition (definition)]]", "[[Lipschitz gradient of the training objective]]", "[[Gradient descent (definition)]]"]
independent-of: [data, target, architecture, initialization, regime]
review: draft
---

Let the training objective $\mathcal{L}$ satisfy the [[Polyak-Lojasiewicz condition (definition)|Polyak–Łojasiewicz inequality]] with constant $\mu$ on the whole parameter space, let $\mathcal{L}^\star$ be its smallest value, and let its gradient be [[Lipschitz gradient of the training objective|Lipschitz with constant $U$]] everywhere. Then [[Gradient descent (definition)|gradient descent]] from any parameters $\theta_0$, with step size $\eta = 1/U$, satisfies

$$\mathcal{L}(\theta_k) - \mathcal{L}^\star \le \left(1 - \frac{\mu}{U}\right)^{k} \bigl( \mathcal{L}(\theta_0) - \mathcal{L}^\star \bigr)$$

for every $k \ge 0$. The excess loss therefore falls by the factor $1 - \mu/U$ at each step.

```quote
Consider problem (1), where $f$ has an $L$-Lipschitz continuous gradient (2), a non-empty solution set $\mathcal{X}^{*}$, and satisfies the PL inequality (3). Then the gradient method with a step-size of $1/L$, $$x_{k+1}=x_{k}-\frac{1}{L}\nabla f(x_{k}),$$ (4) has a global linear convergence rate, $$f(x_{k})-f^{*}\leq\left(1-\frac{\mu}{L}\right)^{k}(f(x_{0})-f^{*}).$$
```

```figure
id: polyak-lojasiewicz-linear-rate
title: Bound on the excess loss of gradient descent under the Polyak–Łojasiewicz inequality, against the number of steps *k*
about: The bound of Theorem 2.1 of Karimi, Nutini and Schmidt: if the inequality holds with constant μ and the gradient is Lipschitz with constant U, gradient descent with step size 1/U has an excess loss of at most (1 − μ/U)^k times its excess loss at the start. The curve is that factor for k from 0 to 1000, on a logarithmic axis, for the ratio μ/U that the control sets. It is the bound, not a simulation: the excess loss of a run lies on or under it.
x: steps *k* | 0 .. 1000
y: excess loss over its value at the start | 0.000001 .. 1 | log
control: q | ratio *μ*/*U* | 0.001 .. 0.05 step 0.001 | 0.01
series: the bound (1 − *μ*/*U*)^*k* | (1 - q)^x
```


## Proof

In the source, in one line: the Lipschitz inequality bounds the decrease of the objective by $-\lVert \nabla_\theta \mathcal{L}(\theta_k) \rVert^2 / (2U)$, and the Polyak–Łojasiewicz inequality bounds that by $-(\mu/U)(\mathcal{L}(\theta_k) - \mathcal{L}^\star)$. Subtracting $\mathcal{L}^\star$ and iterating gives the rate.

## Remarks

- The source writes the objective `f`, its argument `x`, the optimal value `f^{*}` and the Lipschitz constant `L`; the wiki writes $\mathcal{L}$, $\theta$, $\mathcal{L}^\star$ and $U$, because $L$ is the depth of a network here.
- No convexity is assumed, and the source notes that the proof is simpler than the one from strong convexity. The conclusion is about the objective value; it says nothing about the distance of the iterates to a solution.
- The source adds that the same rate holds with the optimal step size at each step, since the best step at each iteration gives a value no larger than the step of size $1/U$ does.
- The inequality is needed on the whole space here, because the iteration may visit any point. The local form, on a ball, is what [[liu2022loss]] prove for wide networks, and their Theorem 6 states the convergence it gives.
