---
type: result
summary: "In a linear network with three weight layers and an L2 penalty, the log of the time that SGD needs to leave a state without one of two modes is linear in the inverse learning rate, over a tenfold range at one batch size."
rigor: empirical
provenance: published
source: "[[ersoy2026noise]]"
locator: "Section 3.3, Figure 2(b) and Appendix A"
assumes: ["[[Jointly Gaussian inputs and outputs with two correlated modes of similar strength]]", "[[Deep linear network (definition)]]", "[[Training starts from a checkpoint that lost modes under a stronger L2 penalty]]", "[[Squared loss]]", "[[L2 regularization (definition)]]", "[[Stochastic gradient descent (definition)]]", "[[Fixed finite width]]"]
quantity: ["[[Escape rate from a basin]]"]
about: ["[[Escape from minima under SGD]]", "[[Grokking]]"]
models: ["[[Deep linear network]]"]
supports: ["[[Grokking is an escape driven by SGD noise from a metastable state that the L2 penalty creates]]"]
review: draft
---

Take the network and the data of [[A deep linear network started without one of its modes learns it abruptly after thousands of epochs of SGD]], with $512$ training examples, a penalty of strength $0.32$ and [[Training starts from a checkpoint that lost modes under a stronger L2 penalty|a start that has only the strong mode]]. Let $\tau$ be the mean number of epochs until the weak mode is learned. At the batch size $B = 64$ and the learning rates $\eta$ of $0.0005$, $0.001$, $0.002$, $0.003$ and $0.005$, $\log \tau$ is close to linear in $B/\eta$, with a coefficient of determination of $0.991$.

```quote
we measured escape times from the rank-1 trapped state at $\beta=0.32$ while varying $\eta_{\mathrm{lr}}\in[5\times 10^{-4},5\times 10^{-3}]$ with batch size fixed at $B=64$. [...] Figure 2(b) shows this Arrhenius plot; the linear fit achieves $R^{2}=0.991$, confirming Eq. (5).
```

> [!notation]
> - $\tau$ — the mean number of epochs until the network leaves the state it started in.

## Method

Each of the five learning rates is run with $50$ seeds and the escape times are averaged. An escape is the epoch at which the test error falls below a level halfway between the plateau and the best value. The scale of the noise is estimated from the trace of the covariance of the gradients, which turns the slope into a barrier.

## Remarks

- Five learning rates at one batch size do not test that the ratio $B/\eta$ is what counts.
- The barrier read from the slope is $0.15 \pm 0.05$. The source computes a barrier of about $0.003$ along the path of least loss, and attributes the difference to the other directions in the space of the weights.
- An exponential dependence on $B/\eta$ is what [[The mean time to escape a valley under SGD grows exponentially with the barrier and the batch-size-to-learning-rate ratio]] derives, under assumptions that this experiment does not check.
- The learning rate of the first figure, $0.08$, is not among the five.
