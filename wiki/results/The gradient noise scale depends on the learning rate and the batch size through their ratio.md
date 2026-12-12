---
type: result
summary: In the source's experiments the gradient noise scale depends on the learning rate and the batch size mainly through their ratio, so multiplying both by the same factor leaves it unchanged.
rigor: empirical
provenance: published
source: "[[mccandlish2018empirical]]"
locator: "Appendix C, Equations (C.1) and (C.2) and Figure 15"
quantity: ["[[Gradient noise scale]]"]
assumes: ["[[The batch is much smaller than the training set]]", "[[Stochastic gradient descent (definition)]]", "[[Adam]]", "[[Cross-entropy loss]]"]
architectures: ["[[Convolutional networks]]", "[[Recurrent networks]]"]
unreported: [initialization]
review: draft
---

In the source's experiments the [[Gradient noise scale|gradient noise scale]] depends on the learning rate $\eta$ and the batch size $B$ mainly through their ratio: the paper measures a temperature $T = \eta / \eta_{\max}$, which for pure SGD in the small-batch regime is approximately $\eta / B$, and finds the full and the simplified noise scale proportional to $1/T$. Multiplying the learning rate and the batch size by the same factor therefore leaves the noise scale unchanged. On the SVHN image-classification task with SGD and on a [[One Billion Word Benchmark|Billion Word]] language model with Adam, the paper changes $\eta$, $B$ or both so that the temperature falls by a factor of 16, and the noise scale rises by that factor and returns to its earlier value once $\eta$ and $B$ are reset.

```quote
However, we have empirically found that noise scale primarily depends on $\epsilon$ and $B$ roughly through the ratio [...] which we refer to as the ‘temperature’ of training. [...] In the case of pure SGD it is approximated by $T\approx\epsilon/B$ in the small batch regime. [...] We also expect that scaling the learning rate and batch size together should leave the noise scale unchanged.
```

> [!notation]
> - $T$ — the temperature of training, the ratio of the learning rate to the learning rate of the best step on the true gradient.
> - $\eta_{\max}$ — the learning rate of the best step in the direction of the true gradient.

## Method

The temperature is $T = \eta / \eta_{\max}$ (Equation C.1), with $\eta_{\max}$ the learning rate of the best step on the true gradient; the noise scale is measured from the norms of the gradients at two batch sizes, averaged exponentially over steps (Appendix A.1). In Figure 15 the source changes either the learning rate, the batch size, or both, so that $T$ falls by a factor of 16 between epochs 1 and 1.5 on SVHN and between 0.02 and 0.03 on Billion Word, and measures the simple noise scale throughout; in each of the three curves it rises by a factor of 16 and returns when the two are reset. The SVHN run uses SGD with an initial $(\eta, B) = (0.18, 128)$ and the Billion Word run an LSTM with Adam and $(6 \times 10^{-4}, 128)$.

## Remarks

- The paper's own qualification is that the measurement assumes the optimizer has reached an effective equilibrium, which it expects to take longer in directions of low curvature (Appendix C).
- The relation is stated for the noise scale, not for the loss: the paper says the noise scale prescribes an optimal batch size at a given temperature rather than an optimal temperature schedule (Appendix C).
- The relation is the reciprocal, up to the number of training examples, of the one the [[Noise scale of the SGD trajectory|noise scale of the SGD trajectory]] has by construction: that scale is the learning rate times the number of examples over the batch size minus one, while the gradient noise scale is proportional to the batch size over the learning rate. The paper states that its measurement is motivated by earlier work which showed that decaying the learning rate and increasing the batch size by the same factor have the same effect in the small-batch regime (Appendix C).
