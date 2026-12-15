---
type: result
summary: For a smooth objective bounded below with unbiased bounded-variance gradients, the randomized stochastic gradient method bounds the expected squared gradient at its random output by the initial gap and noise.
rigor: proved
kind: theorem
provenance: published
source: "[[ghadimi2013stochastic]]"
locator: "Theorem 1(a)"
assumes: ["[[Randomized stochastic gradient method]]", "[[Lipschitz gradient of the training objective]]", "[[Objective bounded below by its smallest value]]", "[[The stochastic gradient is unbiased with bounded variance along the iterates]]"]
independent-of: [data, target, architecture, initialization, regime]
about: ["[[Convergence of SGD on nonconvex objectives]]"]
review: draft
---

Let the training objective $\mathcal{L}$ have a $U$-Lipschitz gradient ([[Lipschitz gradient of the training objective]]) and be bounded below by $L_\star$ ([[Objective bounded below by its smallest value]]). Let the stochastic gradient of [[Stochastic gradient descent (definition)|stochastic gradient descent]] be an unbiased estimate of the gradient with variance at most $\nu^2$ at every iterate it evaluates (for every $t \ge 0$, as in Assumption A1; [[The stochastic gradient is unbiased with bounded variance along the iterates]]). Run the [[Randomized stochastic gradient method]] for $N$ steps with step sizes $\eta_1, \dots, \eta_N$ satisfying $0 < \eta_k < 2/U$ at every step and random output index $J$, and set

$$D := \left[ \frac{2(\mathcal{L}(\theta_0) - L_\star)}{U} \right]^{1/2} .$$

Then

$$\frac{1}{U} \mathbb{E}\bigl[ \lVert \nabla_\theta \mathcal{L}(\theta_J) \rVert^2 \bigr] \le \frac{D^2 + \nu^2 \sum_{k=1}^{N} \eta_k^2}{\sum_{k=1}^{N} (2\eta_k - U \eta_k^2)} ,$$

where the expectation is over the draw of $J$ and the gradient noise.

```quote
Suppose that the stepsizes $\{\gamma_{k}\}$ and
the probability mass function $P_{R}(\cdot)$
in the RSG method are chosen such that $\gamma_{k}<2/L$ and

$$P_{R}(k):=\mathop{\rm Prob}\{R=k\}=\frac{2\gamma_{k}-L\gamma_{k}^{2}}{{\sum_{k=1}^{N}(2\gamma_{k}-L\gamma_{k}^{2})}},\ \ k=1,...,N.$$

(2.3)

Then, under Assumption A1,

- a)

for any $N\geq 1$, we have

$$\frac{1}{L}\mathbb{E}[\|\nabla f(x_{R})\|^{2}]\leq\frac{D_{f}^{2}+\sigma^{2}{\sum_{k=1}^{N}\gamma_{k}^{2}}}{{\sum_{k=1}^{N}(2\gamma_{k}-L\gamma_{k}^{2})}},$$

(2.4)

where the expectation is taken with respect to $R$ and $\xi_{[N]}:=(\xi_{1},...,\xi_{N})$,

$$D_{f}:=\left[\frac{2\left(f(x_{1})-f^{*}\right)}{L}\right]^{\frac{1}{2}},$$

(2.5)

and $f^{*}$ denotes the optimal value of problem (1.1);
```

> [!notation]
> - $D$ — the initial suboptimality scale, $\left[ 2(\mathcal{L}(\theta_0) - L_\star)/U \right]^{1/2}$.

## Proof

In the source, the proof of Theorem 1(a): the descent inequality for a $U$-smooth objective bounds the change of $\mathcal{L}$ at one step by the negative of a weighted squared gradient plus the linear noise term plus a term in the squared gradient norm; taking expectations makes the linear noise term vanish for an unbiased estimate, summing over the $N$ steps telescopes the objective, and dividing by the sum of the step-size weights gives the bound. The source says it does not require the random vectors `\xi_k` across steps to be independent, only the conditional moment conditions of its Assumption A1 at each iterate.

## Remarks

- The source writes the objective `f`, the iterates `x_k`, the step sizes `γ_k`, the random index `R`, the smoothness constant `L`, the noise variance bound `σ`, the optimal value `f^*` and the scale `D_f`; this note writes $\mathcal{L}$, $\theta_{k-1}$ for its $x_k$, $\eta_k$, $J$ for its output index after the shift, $U$, $\nu$, $L_\star$ and $D$. The source's output $x_R$ is $\theta_J$ here.
- The result holds under the source's Assumption A1, which is unbiasedness and a bound on the variance of the stochastic gradient at each iterate. It does not require a second-moment bound on the gradient itself, which is a different condition.
- The bound has the two terms of the descent lemma: the initial suboptimality gap in the numerator $D^2$ and the accumulated noise variance in $\nu^2 \sum \eta_k^2$, divided by the accumulated weight $\sum (2\eta_k - U\eta_k^2)$. It depends on the step sizes and does not by itself assert that the right-hand side tends to zero with $N$.
