---
type: result
summary: With a gradient noise whose variance may be infinite and a smooth objective, clipped stochastic gradient descent reaches a stationary point at the source's optimal rate, $O(N^{-(\alpha-1)/(3\alpha-2)})$, for every moment exponent in (1,2].
rigor: proved
kind: theorem
provenance: published
source: "[[zhang2020adaptive]]"
locator: "Theorem 2, with Remark 3 and Theorem 6"
assumes: ["[[Lipschitz gradient of the training objective]]", "[[Bounded moment of the gradient noise]]", "[[Gradient clipping (definition)]]"]
independent-of: [data, target, architecture, initialization, regime]
review: draft
---

Let the training objective $\mathcal{L}$ have a gradient that is Lipschitz with constant $U$ ([[Lipschitz gradient of the training objective]]), and let its stochastic gradient have noise with a bounded moment of order $\alpha \in (1, 2]$ and scale $\varrho$ ([[Bounded moment of the gradient noise]]). Run [[Gradient clipping (definition)|clipped stochastic gradient descent]] for $N$ steps with a constant step size and a constant clipping threshold, both set from $U$, $\varrho$, $\alpha$, $N$ and the initial suboptimality $F_0$ as the source prescribes, so that each update is the stochastic gradient shortened whenever its norm exceeds the threshold. Then

$$\frac{1}{N} \sum_{k=1}^{N} \mathbb{E}\bigl[ \min\bigl\{ \lVert \nabla_\theta \mathcal{L}(\theta_k) \rVert, \lVert \nabla_\theta \mathcal{L}(\theta_k) \rVert^2 \bigr\} \bigr] = O\bigl( N^{-\frac{2\alpha-2}{3\alpha-1}} \bigr) .$$

```quote
#### Theorem 2 ( Non-convex convergence).

Suppose that $f$ is $L$-smooth and that the stochastic gradients satisfy Assumption 1 for $\alpha\in(1,2]$. Let $\{x_{k}\}$ be the iterates of GClip with parameters $\eta_{k}=\eta=\min\{\frac{1}{4L},\frac{\sigma^{\alpha}}{L\tau^{\alpha}},\frac{1}{24L\tau}\}$ and $\tau_{k}=\tau=\max\{2,48^{1/(\alpha-1)}\sigma^{\alpha/(\alpha-1)},8\sigma,\big(\frac{f_{0}}{\sigma^{2}K}\big)^{\frac{\alpha}{3\alpha-2}}\big/L^{\frac{2\alpha-2}{3\alpha-2}},\}$. Then for $F_{0}:=f(x_{0})-f^{*}$,

$\displaystyle\frac{1}{K}\sum_{k=1}^{K}$

$\displaystyle\mathbb{E}[\min\{\lVert\nabla f(x_{k})\rVert,\lVert\nabla f(x_{k})\rVert^{2}\}]=\mathcal{O}(K^{\frac{-2\alpha+2}{3\alpha-1}}),.$
```

> [!notation]
> - $N$ — the number of steps of the algorithm.
> - $\tau$ — the clipping threshold: the largest norm of the clipped stochastic gradient.
> - $F_0$ — the initial suboptimality: the value of the objective at the starting parameters minus its least value.
> - $c_1$ — the constant of the source's lower bound that sets the least noise scale for which it holds.

## Proof

In the source, Appendix C, by the descent lemma applied to the clipped update and by splitting the expectation over the events that the update is clipped and that it is not. The matching lower bound is Theorem 6, proved in the same appendix: for every $\alpha \in (1,2]$, every smoothness constant, every algorithm and every noise scale $\varrho \ge c_1\sqrt{F_0 U}$, there is an $L$-smooth objective with noise meeting the moment bound on which the gradient after $N$ steps is at least of order $N^{-(\alpha-1)/(3\alpha-2)}$.

## Remarks

- Remark 3 of the source reads the bound as a rate of $O(N^{-(\alpha-1)/(3\alpha-2)})$ on the gradient norm, which is the rate of the lower bound of Theorem 6 and of Table 1 of the source. The display of Theorem 2 has $3\alpha-1$ in its denominator where the remark has $3\alpha-2$; the note keeps the theorem's display and records the discrepancy. Under the remark's reading, at $\alpha = 2$ the rate is the usual $O(N^{-1/4})$ of non-convex stochastic gradient descent; the theorem's display gives $O(N^{-2/5})$ there instead, which would not match that rate.
- The source writes the objective as `f`, the parameters as `x`, the noise scale as `sigma` and the step size as `eta`; this note writes $\mathcal{L}$, $\theta$, $\varrho$ and $\eta$, as the [[Notation]] does. Its `G` in the words of the quote and `sigma` in its formula are the same scale.
- The theorem holds for an arbitrary smooth objective and says nothing about transformers: it does not claim that the noise of a transformer meets the moment bound, nor that the rate is what makes Adam beat SGD in practice. The source's own measurement of the noise of BERT is a separate empirical statement.
- The step size and threshold are constants of the theorem, so the result is not a statement about a schedule; and the momentum, bias correction and coordinate-wise scaling of [[Adam]] do not appear in the algorithm the theorem is about.