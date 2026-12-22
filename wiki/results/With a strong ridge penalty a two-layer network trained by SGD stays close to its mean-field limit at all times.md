---
type: result
summary: With a ridge penalty above a threshold, the output of a two-layer network trained by one-pass SGD is within order one over the square root of the width of its mean-field limit, with a constant that does not grow with time.
rigor: proved
kind: theorem
provenance: published
source: "[[guillin2026uniform]]"
locator: "Section 2.3, Theorem 1 and Application to the network output"
assumes: ["[[Bounded unit with a bounded gradient that is Lipschitz]]", "[[Initial neurons and data that satisfy a transportation inequality]]", "[[One-pass SGD]]", "[[Squared loss]]", "[[Ridge penalty above the contraction threshold of the neurons]]", "[[Independent initial neurons]]", "[[Width above a threshold]]"]
independent-of: [target]
uses: ["[[Mean-field limit (definition)]]", "[[Wasserstein distance of order one]]"]
models: ["[[Two-layer network]]"]
about: ["[[Mean-field limit]]"]
review: draft
---

Let a two-layer network with $m$ units compute $f_m(x;\theta)=\frac1m\sum_{j=1}^m\upsilon(x;\theta_j)$, where the unit $\upsilon$ is [[Bounded unit with a bounded gradient that is Lipschitz|bounded with a bounded Lipschitz gradient]]. Its neurons $\theta_j\in\mathbb{R}^D$ [[Independent initial neurons|start as independent draws]] from a law $\rho_0$, and [[Initial neurons and data that satisfy a transportation inequality|$\rho_0$ and the data satisfy a transportation inequality, with bounded labels]]. Train it by [[One-pass SGD|one-pass SGD]] on the [[Squared loss|squared loss]] with a ridge penalty of strength $\lambda$,

$$\theta_j\leftarrow\Bigl(1-\frac{\eta\lambda}{m}\Bigr)\theta_j+\frac{\eta}{m}\bigl(y-f_m(x;\theta)\bigr)\nabla_\theta\upsilon(x;\theta_j)\qquad\text{for each new example }(x,y),$$

where [[Ridge penalty above the contraction threshold of the neurons|$\lambda$ exceeds the contraction threshold $\lambda_\star$]]. Let the training time $t$ stand for $\lfloor mt\rfloor$ steps, let $\hat\rho_t$ be the empirical distribution of the neurons at that time, and let $\rho_t$ be its [[Mean-field limit (definition)|mean-field limit]], which computes the function $f_{\rho_t}$. If the [[Width above a threshold|width is above a threshold]] that grows as the penalty approaches $\lambda_\star$, there is a constant $C$, independent of the width and of the time, such that for every $t\geq0$ and every $\delta\in(0,1)$ the following bounds hold, each with probability at least $1-\delta$.

- For the output at a fixed input $x$, with $\theta$ the parameters at time $t$,

$$\bigl|f_m(x;\theta)-f_{\rho_t}(x)\bigr|\leq C\sqrt{\frac{1+\log(2/\delta)}{m}} .$$

- For the neurons themselves, in the [[Wasserstein distance of order one]],

$$W_1(\hat\rho_t,\rho_t)\leq C\left(m^{-1/\max(1,D)}+m^{-1/2}+\sqrt{\frac{\log(2/\delta)}{m}}\,\right) .$$

> [!notation]
> - $\hat\rho_t$ — the empirical distribution of the neurons at training time $t$.
> - $\rho_t$ — the distribution of the neurons in the mean-field limit at training time $t$.
> - $C$ — a constant that depends on the bounds in the conditions, on the penalty and on the learning rate, and not on the width or the time.
> - $\delta$ — the failure probability.

```quote
Then there exists $C>0$ (independent of $N$ and $t$) such that for any $t\geq 0$ and $\delta\in(0,1)$, with probability $1-\delta$,

$$\Delta_{t}^{N,\circ}\leq C\,\kappa_{N}+C\sqrt{\frac{\log(2/\delta)}{N}}.$$

with $\kappa_{N}\to 0$ as $N\to\infty$ given in Proposition 2.
```

## Proof

In the source, Section 3, in two steps. The penalty makes one step of SGD a contraction: two networks that see the same example get closer, in the distance added up over the neurons. A transportation inequality for the law of the initial neurons and of the data therefore passes to the law of the parameters at every step with a constant that does not grow with the number of steps, and gives the deviation from the mean. The mean distance to the limit is bounded by coupling the neurons with independent copies that follow the limit. The contraction again keeps the error from adding up.

## Remarks

- **How long it holds.** All training times, with a constant that does not depend on the time. The probability is for each time separately: the source does not bound the largest deviation over the whole run. The mean deviation is bounded uniformly in time (Proposition 2).
- **What it costs.** The penalty has to exceed $\lambda_\star$, which does not shrink with the width. The bound of [[SGD converges to the distributional dynamics of a two-layer network]] needs no penalty and grows exponentially with the time.
- The same condition pulls the neurons of one network together, so late in training the network computes nearly what a single unit computes. The source does not say this. It is an original statement of the wiki with a proof: [[A ridge penalty above the contraction threshold makes the neurons of a two-layer network converge to one another]].
- The bound on the neurons gets weak as the number $D$ of parameters of a unit grows. The source also bounds an average over one-dimensional projections, the sliced Wasserstein distance, at the rate $m^{-1/2}$ in every dimension. It mentions that logarithmic corrections are possible in low dimension and does not track them (remark after Proposition 2).
- The source says nothing about how well the network fits the target, and it has no experiments.
- [[A finite two-layer network stays close to its mean-field limit at all times when the loss of the limit decays fast enough]] reaches all times without a penalty, under a condition on the loss of the limit.
