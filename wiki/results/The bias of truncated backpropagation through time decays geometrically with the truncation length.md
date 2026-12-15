---
type: result
summary: Under a geometric decay of the backpropagated gradient in expectation, the bias of the truncated estimator is bounded by a term that decays geometrically with the truncation length.
rigor: proved
kind: theorem
provenance: published
source: "[[aicher2019adaptively]]"
locator: "Theorem 1"
assumes: ["[[Gradient norms decay geometrically in expectation for large lags]]", "[[Truncated backpropagation through time]]"]
independent-of: [target, architecture, initialization, regime]
architectures: ["[[Recurrent networks]]"]
about: ["[[Accuracy of truncated recurrent gradients]]"]
review: draft
---

Consider a [[Recurrent network (definition)|recurrent network]] with parameters $\theta$, trained on an [[Additive per-step objective|additive per-step objective]] whose loss at step $s$ is $\mathcal{L}_s$, and write $\nu_k$ for the norm of the gradient of the loss at a random step $s$ with respect to the hidden state $k$ lags earlier,

$$\nu_k = \left\lVert \frac{\partial \mathcal{L}_s}{\partial h_{s-k}} \right\rVert .$$

Assume that for the parameters $\theta$ there are $\beta \in (0, 1)$ and $\tau \ge 0$ with $\mathbb{E}\,[\nu_{k+1}] \le \beta \, \mathbb{E}\,[\nu_k]$ for every $k \ge \tau$ ([[Gradient norms decay geometrically in expectation for large lags]]), and that the derivative of the state with respect to the parameters is bounded by $M$. Then the bias of the [[Truncated backpropagation through time|truncated]] estimator $\hat g_C$, which backpropagates $C$ steps, is bounded,

$$\lVert \mathbb{E}\,[\hat g_C(\theta)] - g(\theta) \rVert \le \mathcal{E}(C, \theta),$$

where $\mathcal{E}(C, \theta)$ is $M \, \mathbb{E}\,[\sum_{k=C+1}^{\tau-1} \nu_k + \frac{\nu_\tau}{1 - \beta}]$ for $C < \tau$ and $M \, \mathbb{E}\,[\nu_\tau] \frac{\beta^{C-\tau}}{1 - \beta}$ for $C \ge \tau$, so it decays geometrically in $C$ past the lag $\tau$. The relative bias is bounded by $\Delta(C, \theta) = \mathcal{E}(C, \theta) / (\max_{k \le C} \lVert \mathbb{E}\, \hat g_k(\theta) \rVert - \mathcal{E}(k, \theta))$ whenever the denominator is positive, and this bound too decays geometrically for large $C$, since the denominator is monotone increasing. The geometric decay of $\Delta$ therefore ensures that the smallest truncation length with *guaranteed* relative bias below a tolerance $\delta$, $\kappa(\delta, \theta) = \min_C \{ \Delta(C, \theta) < \delta \}$, is small; the claim is about the length the bound guarantees, not about the length the estimate actually needs.

```quote
Theorem 1 (Bias Bound) . If (A-1) and (A-2) hold for $\theta$, then the absolute bias is upper bounded as

$$\|\mathbb{E}\,[\hat{g}_{K}(\theta)]-g(\theta)\|\leq\mathcal{E}(K,\theta)$$

where [...] Note that $\mathcal{E}(K,\theta)$ decays geometrically for $K\geq\tau$ and therefore $\Delta(K,\theta)$ decays geometrically for large enough $K$ (as the denominator is monotone increasing).

Using this upper bound, we define $\kappa(\delta,\theta)$ to be the smallest truncation length for the parameters $\theta$ with guaranteed relative bias less than $\delta$. [...] The geometric decay in $\Delta(K,\theta)$ ensures $\kappa(\delta,\theta)$ is small.
```

> [!notation]
> - $\nu_k$ — the norm of the gradient of the loss at a random step with respect to the hidden state $k$ lags earlier; the source writes it `\phi_{k}`.
> - $s$ — the step of the random loss whose gradient norm $\nu_k$ measures; the source draws it at random.
> - $\mathcal{E}$ — the bound on the absolute bias of the truncated estimator; the source writes it `\mathcal{E}(K,\theta)`.
> - $\Delta$ — the bound on the relative bias of the truncated estimator; the source writes it `\Delta(K,\theta)`.
> - $\kappa$ — the smallest truncation length with relative bias below the tolerance $\delta$; the source writes it `\kappa(\delta,\theta)`.
> - $\beta$ — the geometric decay factor of the expected gradient norm for lags beyond $\tau$.
> - $\tau$ — the lag beyond which the geometric decay of the expected gradient norm starts.
> - $M$ — the bound on the norm of the derivative of the state with respect to the parameters.
> - $g$ — the full gradient of the objective at $\theta$; $\hat g_C$ is the estimator truncated at $C$ steps.

## Proof

In the source, Appendix B.1. The bias is the sum of the dropped terms of the gradient, each carrying the Jacobian product between the parameter's step and a loss more than $C$ steps later; assumption (A-1) bounds the expected norms of those terms geometrically past the lag $\tau$, and (A-2) bounds the derivative of the state with respect to the parameters by $M$.

## Remarks

- The condition (A-1) is weaker than a uniform contraction: it holds in expectation and only for lags beyond $\tau$, and the source shows examples — a nilpotent linear recurrence and an unstable recurrence with resetting inputs — that satisfy it without the recurrence being a contraction. The source contrasts it with the stable-training restriction of Miller and Hardt (2019), which it says prevents the recurrence from learning long-term dependencies (Section 2.2).
- The source writes the estimator as backpropagating a single random loss $\mathcal{L}_s$ for $K$ steps; its Eq. (3). The definition of the truncated estimator in the wiki is the same estimator over a subsequence of length $C$ with the carried state.
- The statement bounds the bias of the estimator at a fixed $\theta$; it does not say what training then finds, which [[Stochastic gradient descent with bounded relative bias converges at a rate that degrades by one over one minus the bias]] takes up.
- The hypothesis is relative to the inputs: the source writes the set of parameters that satisfy (A-1) for the inputs $X = x_{1:T}$ as $\Theta_{\beta,\tau}^{X}$, and its two examples are parameters that satisfy (A-1) for one input sequence and not for another. The bound is therefore a property of the parameters and the input sequence together, which is why the note records no condition on the data.
- The gradient norms are random variables, because the step $s$ is drawn at random; the bound is on their expectations. In high-dimensional hidden states the Euclidean norm can decay slowly because of a few dimensions that matter little for the parameter gradient, which the source discusses in Section 5.4.
- The statement is about the estimator's bias; the wiki has no theorem that the direction of the estimate recovers the direction of the full gradient when the decay is not geometric.