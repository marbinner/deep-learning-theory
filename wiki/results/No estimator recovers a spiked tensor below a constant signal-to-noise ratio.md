---
type: result
summary: "For a spiked tensor of order k, every estimator has expected loss at least 1/32 when the signal-to-noise ratio is at most the square root of k over 10, whatever computation it uses."
rigor: proved
kind: theorem
provenance: published
source: "[[montanari2014statistical]]"
locator: "Theorem 1"
models: ["[[Tensor PCA]]"]
assumes: ["[[Spiked tensor model]]"]
quantity: ["[[Spike recovery loss]]"]
uses: ["[[Spike recovery loss]]"]
independent-of: [target, architecture, initialization, objective, algorithm, regime]
review: draft
---

Let $T$ be an observation of a [[Spiked tensor model]] of order $k$ and dimension $d$, and let $\hat v$ be any estimator of the planted vector $v^\star$: any unit vector computed from $T$. For every $d \ge 4$, if $\beta \le \sqrt{k/10}$ then

$$\mathbb{E}\, \operatorname{Loss}(\hat v, v^\star) \ge \frac{1}{32} .$$

The bound holds for every estimator, with no restriction on the computation it uses, and for every dimension from four on; it says that no amount of computation recovers the planted vector when the signal-to-noise ratio is below a constant that depends on the order only.

```quote
For any estimator $\mathbf{\widehat{v}}=\mathbf{\widehat{v}}(\mathbf{X})$ of $\mathbf{v_{0}}$ from data $\mathbf{X}$, such that $\|\mathbf{\widehat{v}}(\mathbf{X})\|_{2}=1$ (i.e. $\mathbf{\widehat{v}}:\otimes^{k}\mathbb{R}^{n}\to\mathbb{S}^{n-1}$), we have, for all $n\geq 4$, [...] $\beta\leq\sqrt{\frac{k}{10}}\;\;\Rightarrow\;\;\mathbb{E}\,{\sf Loss}(\mathbf{\widehat{v}},\mathbf{v_{0}})\geq\frac{1}{32}\,.$
```

## Proof

The source proves it in Appendix A. It packs the sphere with a maximal set of unit vectors at mutual distance at least a fixed radius, and bounds the Kullback–Leibler divergence between the laws of the observation under two planted vectors by $2d\beta^2/k$ (Lemma A.1). A bound on the divergence of that order makes the laws of the observation under two packed vectors hard to tell apart, and the expected loss of any estimator is then bounded below; the source's constant is $1/32$ at $\beta \le \sqrt{k/10}$.

## Remarks

- The source writes the dimension `n`; this note writes $d$. The source's `Loss` is [[Spike recovery loss]].
- The threshold is a constant in the dimension, and the source's Theorem 2 matches it in the dimension: both thresholds depend on the order only, and the maximum likelihood estimator recovers the vector when the signal-to-noise ratio exceeds a constant of order $\sqrt{k\log k}$ ([[The maximum likelihood estimator of a spiked tensor recovers the spike above a constant signal-to-noise ratio]]). The two together locate the information-theoretic threshold of the model between constants that depend on the order only.
- The statement is about the expectation of the loss, not about a probability of success at a given run; the source's conclusion is that no estimator can do significantly better than the maximum likelihood estimator, in expectation.
