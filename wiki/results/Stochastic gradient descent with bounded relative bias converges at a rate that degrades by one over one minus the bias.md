---
type: result
summary: Stochastic gradient descent with a gradient estimate whose relative bias is bounded by delta below one converges at the rate of the unbiased case multiplied by one over one minus delta.
rigor: proved
kind: theorem
provenance: published
source: "[[aicher2019adaptively]]"
locator: "Theorem 2"
assumes: ["[[Stochastic gradient descent (definition)]]", "[[The gradient estimator has bounded variance around its own mean]]", "[[Lipschitz gradient of the training objective]]"]
independent-of: [target, architecture, initialization, regime]
architectures: ["[[Recurrent networks]]"]
about: ["[[Accuracy of truncated recurrent gradients]]"]
review: draft
---

Let the objective $\mathcal{L}$ have an $L$-Lipschitz gradient and let the stochastic gradient estimator $\hat g(\theta)$ at every iterate $\theta_n$ have a relative bias bounded by $\delta < 1$,

$$\lVert \mathbb{E}\,[\hat g(\theta)] - g(\theta) \rVert \le \delta \, \lVert g(\theta) \rVert ,$$

and a variance around its own mean bounded by $\sigma_g^2$. Then stochastic gradient descent with stepsizes bounded by $\frac{1-\delta}{L(1+\delta)^2}$ has, over its first $N+1$ iterates,

$$\min_{n=1,\ldots,N+1} \lVert g(\theta_n) \rVert^2 \le \frac{2 D_\mathcal{L} + L \sigma_g^2 \sum_{n=1}^{N} \eta_n^2}{(1-\delta) \sum_{n=1}^{N} \eta_n},$$

where $D_\mathcal{L}$ is the drop in the objective from the first iterate to its minimum. At the optimal fixed stepsize $\eta_n = \sqrt{2 D_\mathcal{L}/(N L \sigma_g^2)}$ this bound becomes

$$\min_{n=1,\ldots,N+1} \lVert g(\theta_n) \rVert^2 \le \frac{1}{1-\delta} \sqrt{\frac{8 D_\mathcal{L} L \sigma_g^2}{N}},$$

which is the bound of the unbiased case, $\delta = 0$, times the factor $(1 - \delta)^{-1}$: that factor is the price of the bias. With the decaying stepsize $\eta_n = \eta \, n^{-1/2}$, used when the constants are unknown, the rate is instead $(1-\delta)^{-1} \log n / \sqrt{n}$.

```quote
Theorem 2 (SGD with Biased Gradients) . If the relative bias of $\hat{g}(\theta)$ is bounded by $\delta<1$ for all $\theta_{n}$ and (A-3) and (A-4) both hold, then SGD, Eq. (10), with stepsizes $\gamma_{n}\leq\frac{1-\delta}{L(1+\delta)^{2}}$ satisfies [...] When $\delta=0$, Thm. 2 reduces to the smooth non-convex convergence rate bound Ghadimi and Lan (2013). The price of biased gradients in SGD is the factor $(1-\delta)^{-1}$.
```

> [!notation]
> - $g(\theta)$ — the full gradient $\nabla_\theta \mathcal{L}(\theta)$ at the parameters $\theta$, which the estimator's mean is compared with.
> - $\delta$ — the bound on the relative bias of the stochastic gradient estimator.
> - $D_\mathcal{L}$ — the drop in the objective from the first iterate to its minimum over the parameters.
> - $N$ — the number of steps of the run.
> - $\kappa(\delta, \theta)$ — the smallest truncation length with guaranteed relative bias below $\delta$; the source writes it `\kappa(\delta,\theta)`.

## Proof

In the source, Appendix B.2. The proof adapts the non-convex convergence analysis of unbiased stochastic gradient descent to an estimator whose expectation may differ from the gradient by a relative factor $\delta$, and tracks the error through the descent lemma; the factor $(1-\delta)^{-1}$ comes from the bias term in the expected decrease of the objective.

## Remarks

- The Lipschitz-gradient assumption of the source holds for recurrences with smooth activations such as the sigmoid or the hyperbolic tangent, and not for the rectified linear unit (the source's remark after (A-3)).
- The source writes the stepsize as `\gamma_{n}` and the variance bound as `\sigma^{2}`; this note writes the stepsize $\eta_n$, the wiki's learning rate with a subscript, and the variance bound $\sigma_g^2$, because the wiki reserves `\sigma` for the standard deviation of the label noise.
- The bound of Eq. (12) holds at every stepsize under the cap; the factor $(1-\delta)^{-1}$ against the unbiased rate is read off at the optimal fixed stepsize, Eq. (13), and the decaying stepsize of Eq. (14) pays an extra $\log n$. The theorem bounds the best iterate's gradient norm, not which iterate is best; the source says a random stopping time or variance reduction would handle this and leaves it open (Section 3.3).
- The estimator's relative bias is what [[The bias of truncated backpropagation through time decays geometrically with the truncation length]] bounds for the truncated estimator; the adaptive estimator $\hat g(\theta) = \hat g_{\kappa(\delta,\theta)}(\theta)$, which truncates BPTT after $\kappa(\delta,\theta)$ steps, "therefore has relative bias less than $\delta$" only where (A-1) holds, and Theorem 2 then bounds SGD when that bias bound holds at the iterates. Here $\kappa(\delta,\theta)$ is the smallest truncation length with guaranteed relative bias below $\delta$.
- The source notes the result extends earlier work on SGD with biased gradients (Chen and Luss, 2018), which controlled the relative error with high probability, with weaker bounds (Section 3.3, footnote); Appendix B.3 adds that the present result assumes the relative error is bounded in expectation.
- The hypothesis is relative to the inputs, as the bias bound it is meant to be combined with is: the source writes the set of parameters that satisfy (A-1) for the inputs $X$ as $\Theta^{X}$. The note therefore records no condition on the data.
- The statement is about convergence of the optimizer; it says nothing about which local minimum or which function the recurrence learns.