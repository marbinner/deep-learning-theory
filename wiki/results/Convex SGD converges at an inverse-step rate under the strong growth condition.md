---
type: result
summary: On a convex smooth finite average satisfying the pointwise strong growth condition and with a minimizer, constant-step-size SGD has expected excess objective of order one over the step count.
rigor: proved
kind: theorem
provenance: published
source: "[[schmidt2013fast]]"
locator: "Section 7"
assumes: ["[[Convex training objective]]", "[[Lipschitz gradient of the training objective]]", "[[Uniform strong growth condition]]", "[[Stochastic gradient descent (definition)]]"]
independent-of: [data, target, architecture, initialization, regime]
shows: []
quantity: ["[[Suboptimality of an iterate]]"]
uses: []
models: []
architectures: []
review: draft
---

Let the training objective be the finite average $\mathcal{L}(\theta) = \frac{1}{n}\sum_{i=1}^{n} \ell_i(\theta)$ of differentiable per-example losses. Suppose that $\mathcal{L}$ is convex ([[Convex training objective]]), has a $U$-Lipschitz gradient ([[Lipschitz gradient of the training objective]]), satisfies the [[Uniform strong growth condition]] with constant $\kappa$, and has a minimizer $\theta^\star$. Run [[Stochastic gradient descent (definition)|stochastic gradient descent]] from any $\theta_0$, each step drawing an index $i_t$ uniformly from $\{1,\dots,n\}$ with the constant step size $\eta = 1/(U\kappa^2)$. Then, for every $k \ge 1$,

$$\mathbb{E}\bigl[\mathcal{L}(\theta_{k+1})\bigr] - \mathcal{L}(\theta^\star) \le \frac{2(\kappa^2 - 1)\bigl(\mathcal{L}(\theta_0) - \mathcal{L}(\theta^\star)\bigr) + U\kappa^2 \lVert \theta_0 - \theta^\star \rVert^2}{2k},$$

where the expectation is over the drawn indices. The expected excess objective therefore decays as $O(1/k)$.

```quote
We now turn to the case where $f$ is convex but not necessarily strongly convex. In this case, we show that if at least one minimizer $x^{*}$ exists, then a step size of $\alpha=\frac{1}{LB^{2}}$ leads to an $O(1/k)$ error. By convexity, we have for any minimizer $x^{*}$ that

$$f(x_{k})\leq f(x^{*})+\langle f^{\prime}(x_{k}),x_{k}-x^{*}\rangle,$$

and thus for any $\beta\leq 1$ that

$$f(x_{k})\leq\beta f(x_{k})+(1-\beta)f(x^{*})+(1-\beta)\langle f^{\prime}(x_{k}),x_{k}-x^{*}\rangle.$$

[...]

Using $\alpha=\frac{1}{LB^{2}}$, we can make all terms in $\|f^{\prime}(x_{k})\|$ cancel out by choosing $\beta=1-\frac{1}{B^{2}}$ because

$$\alpha(1-\beta)B^{2}-2\alpha+L\alpha^{2}B^{2}=\alpha-2\alpha+\alpha=0.$$

We now take the expectation of (15) with respect to $\{e_{0},e_{1},\dots,e_{k-1}\}$ and note that $(1-\beta)/\alpha=L$ to obtain

$$E[f(x_{k+1})]-f(x^{*})\leq\beta E[f(x_{k})]-\beta f(x^{*})+\frac{L}{2}\left(E[\|x_{k}-x^{*}\|^{2}]-E[\|x_{k+1}-x^{*}\|^{2}]\right).$$

If we sum up the error from $k=0$ to $(n-1)$, we have

$\displaystyle\sum_{k=0}^{n-1}\left(E[f(x_{k+1})]-f(x^{*})\right)$
$\displaystyle\leq\beta\sum_{k=0}^{n-1}\left(E[f(x_{k})]-f(x^{*})\right)+\frac{L}{2}\left(\|x_{0}-x^{*}\|^{2}-E[\|x_{n}-x^{*}\|^{2}]\right)$

$\displaystyle\leq\beta\sum_{k=1}^{n}\left(E[f(x_{k})]-f(x^{*})\right)+\beta\left(f(0)-f(x^{*})\right)+\frac{L}{2}\|x_{0}-x^{*}\|^{2}\;.$

Hence, we have

$\displaystyle(1-\beta)\sum_{k=0}^{n-1}\left(E[f(x_{k+1})]-f(x^{*})\right)$
$\displaystyle\leq\beta\left(f(0)-f(x^{*})\right)+\frac{L}{2}\|x_{0}-x^{*}\|^{2}\;.$

Since $E[f(x_{k+1})]$ is a non-increasing function of $k$, the sum on the left-hand side is larger than $k$ times its last element. Hence, we get

$\displaystyle E[f(x_{k+1})]-f(x^{*})$
$\displaystyle\leq\frac{1}{k}\sum_{i=0}^{k-1}(E[f(x_{i+1})]-f(x^{*}))$

$\displaystyle\leq\frac{\beta\left(f(0)-f(x^{*})\right)+\frac{L}{2}\|x_{0}-x^{*}\|^{2}}{k(1-\beta)}$

$\displaystyle=\frac{2(B^{2}-1)\left(f(0)-f(x^{*})\right)+LB^{2}\|x_{0}-x^{*}\|^{2}}{2k}$
```

## Proof

The source proves this in Section 7. It combines the expected descent inequality with a convexity bound that replaces the excess objective by an inner product and a distance term, chooses the step size $1/(U\kappa^2)$ so that the squared-gradient terms cancel, and sums the resulting recursion over the steps. Monotonicity of the expected objective turns the bound on the sum into the bound on the last iterate.

## Remarks

- The source writes the objective as `f`, the parameters as `x_k`, a minimizer as `x^*`, the step size as `\alpha`, the smoothness constant as `L`, the growth constant as `B`, and the convexity weight as `\beta`; the wiki writes $\mathcal{L}$, $\theta_k$, $\theta^\star$, $\eta$, $U$, $\kappa$. The convexity weight is only an internal constant of the proof.
- The bound is stated in expectation for one uniformly drawn example per step; it needs a minimizer to exist but not strong convexity.
- The source's `f(0)` denotes the objective at the initial iterate, written $\mathcal{L}(\theta_0)$ here.
