---
type: assumption
summary: The stochastic gradient is unbiased and the moment of its distance from the full gradient of order below two has an expectation bounded by a constant at every parameter, so that its variance may be infinite.
axis: algorithm
source: "[[zhang2020adaptive]]"
locator: "Assumption 1"
review: draft
---

There are an exponent $\alpha \in (1, 2]$ and a scale $\varrho > 0$ such that at every parameter $\theta$ the gradient estimated on a minibatch is unbiased and the noise it adds has

$$\mathbb{E}\bigl[ \lVert \varepsilon_t \rVert^\alpha \bigr] \le \varrho^\alpha ,$$

where the noise $\varepsilon_t$ is the difference between the gradient on the minibatch and the gradient of the training objective on the whole training sample.

The noise is called **heavy-tailed** when $\alpha < 2$. At $\alpha = 2$ the condition is the usual bound on the variance; below two it bounds a moment of order less than two, so a distribution such as a Pareto or a stable law, whose variance is infinite, meets it.

```quote
There exists positive real numbers $\alpha\in(1,2]$ and $G>0$ such that for all $x$,
$\mathbb{E}[\|g(x)-\nabla f(x)\|^{\alpha}]\leq\sigma^{\alpha}$. We say noise is heavy-tailed if $\alpha<2.$
```

> [!notation]
> - $\alpha$ — the moment exponent of the gradient noise: the order whose moment is assumed bounded.
> - $\varepsilon_t$ — the noise of the stochastic gradient at step $t$: the difference between the gradient on the minibatch and the gradient on the whole training sample.
> - $\varrho$ — the noise scale: the bound on the moment of order $\alpha$ of the difference between the stochastic and the full gradient.

## Remarks

- The source writes the objective as `f`, the parameters as `x` and the noise scale as `sigma`, and its `G` in the quote is the same scale; this note writes $\mathcal{L}$, $\theta$ and $\varrho$, because the wiki's $\sigma$ is the standard deviation of the label noise and Adam's running second moment uses `nu`.
- At $\alpha = 2$ this is the bounded variance of the stochastic gradient, and every setup that meets that condition meets this one with the same scale; the converse fails, which is the case the source is about.
- The condition is on the gradient estimate and so on the algorithm: it fixes how noisy the estimate is, not the objective. It permits the noise to have no finite variance, so a theorem that assumes it cannot use the variance of the gradient anywhere in its proof.