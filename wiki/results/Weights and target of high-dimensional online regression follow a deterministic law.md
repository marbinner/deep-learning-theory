---
type: result
summary: "With a number of steps proportional to the dimension, the joint empirical distribution of weights and target in online regularized linear regression converges to the solution of a nonlinear partial differential equation."
rigor: proved
kind: theorem
provenance: published
source: "[[wang2017scaling]]"
locator: "Theorem 1; proof in Section VI"
assumes: ["[[Linear predictor]]", "[[Online linear regression with standardized independent covariates]]", "[[Initial weights and target with a limiting joint distribution of entries]]", "[[Squared loss with a separable regularizer of Lipschitz derivative]]", "[[One-pass SGD]]", "[[Online steps in proportion to a growing input dimension]]"]
uses: ["[[The empirical measure of an exchangeable Markov chain is a Markov chain]]"]
models: ["[[Linear regression]]"]
review: draft
---

Consider [[Online linear regression with standardized independent covariates|online linear regression]] in dimension $d$ by the update

$$w_{t+1} = \mathcal{T}\Bigl( w_t + \eta \bigl( y_t - \tfrac{1}{\sqrt d} x_t^\top w_t \bigr) \tfrac{1}{\sqrt d} \, x_t \Bigr) , \qquad \mathcal{T}(u) = u - \tfrac1d \, r(u) \text{ entry by entry} ,$$

where $r$ is the [[Squared loss with a separable regularizer of Lipschitz derivative|Lipschitz derivative of a regularizer]]. Let $\hat\nu_t$ be the empirical measure of the $d$ pairs $(w_{t,i}, w^\star_i)$. Suppose that at the start it [[Initial weights and target with a limiting joint distribution of entries|converges weakly, with bounded fourth moments]], to a measure $\nu_0$. Then, with a [[Online steps in proportion to a growing input dimension|number of steps in proportion to the dimension]] as $d \to \infty$, the process $\hat\nu_{\lfloor \tau d \rfloor}$, in the rescaled time $\tau \ge 0$, converges weakly to a deterministic path $\nu_\tau$, the unique solution of

$$\langle \nu_\tau, g \rangle = \langle \nu_0, g \rangle + \int_0^\tau \Bigl\langle \nu_s, \bigl[ \eta (w^\star - w) - r(w) \bigr] \partial_w g + \tfrac{\eta^2}{2} \bigl( \sigma^2 + e_s \bigr) \, \partial_w^2 g \Bigr\rangle \, \mathrm{d}s , \qquad e_s = \bigl\langle \nu_s, (w - w^\star)^2 \bigr\rangle ,$$

for all positive, bounded and three times continuously differentiable functions $g(w, w^\star)$, where $\langle \nu_\tau, g \rangle$ is the integral of $g$ against $\nu_\tau$.

```quote
Then, as $n\rightarrow\infty$, the measure-valued stochastic process $\mu_{t}^{n}(x,\xi)$ associated with the regularized regression algorithm converges weakly to a deterministic measure-valued process $\mu_{t}(x,\xi)$. Moreover, $\mu_{t}(x,\xi)$ is the unique solution to the following nonlinear PDE (given in the weak form): for any positive, bounded and $C^{3}$ test function $f(x,\xi)$,
```

> [!notation]
> - $\mathcal{T}$ — the entrywise map that applies the regularizer after a gradient step.
> - $u$ — an argument of $\mathcal{T}$.
> - $\nu$ — a probability measure on the plane of a weight $w$ and a target entry $w^\star$: $\hat\nu_t$ is the joint empirical measure of the weights and the target after $t$ steps, and $\nu_\tau$ its limit.
> - $s$ — a rescaled time between $0$ and $\tau$.
> - $g$ — a test function of a weight and a target entry.
> - $e_s$ — the mean squared distance between weight and target under $\nu_s$.

## Proof

Section VI of the source. [[The empirical measure of an exchangeable Markov chain is a Markov chain|Exchangeability]] makes the empirical measure a Markov chain. The source computes the drift and the variance of its integrals against test functions, shows that the variance vanishes, and identifies the limit by the uniqueness of the equation.

## Remarks

- The theorem covers a number of steps that is a fixed multiple of the dimension. It says nothing on what happens after more steps than that, at fixed $d$.
- One weight vector is trained, by a step on one fresh sample at a time. The learning rate acts in units of $1/d$ through the scaling of the inputs.
- The closed state is the whole measure $\nu_\tau$. Without a regularizer the error should close by itself: putting $g = (w - w^\star)^2$ into the equation gives $\mathrm{d}e_\tau/\mathrm{d}\tau = -2\eta e_\tau + \eta^2(\sigma^2 + e_\tau)$. The source does not take this step, and this $g$ is not bounded as the theorem asks. A nonlinear $r$ brings in further moments.
- The source has a version for online principal component analysis (Theorem 2) and for a general family of exchangeable chains (Theorem 3).
