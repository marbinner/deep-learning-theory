---
type: result
summary: On MNIST the jamming transition sits at a smaller number of parameters than for random data, is independent of depth, and comes with a power-law gap distribution with a tentatively larger exponent.
rigor: empirical
provenance: published
source: "[[geiger2019jamming]]"
locator: "Section VII, Figures 9 and 10"
assumes: ["[[Hinge loss]]", "[[Proper initialization leads to zero loss]]"]
unreported: [target, algorithm]
shows: []
quantity: ["[[Number of parameters needed to fit the data]]"]
uses: []
models: []
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Let the data be the MNIST pictures of even and odd digits, reduced to their first $10$ principal components, and the network a fully connected network with [[Hinge loss]] trained from a [[Proper initialization leads to zero loss|proper initialization]]. **The fraction of unsatisfied examples $N_\Delta/N$ jumps discontinuously at the transition, at a value of about $0.5$; the number of parameters $N^\star$ needed to fit the data is essentially independent of the depth, especially at larger $P$, and significantly smaller than for random data, a difference that grows with the number of examples; and the distribution of negative overlaps suggests a power law with an exponent $\gamma = 0.25$, slightly larger than the $0.2$ of random data, though the source says it is unclear whether the difference is significant.**

```quote
A key difference between random and structured data however is the location $N^{*}$ of the transition, shown in Fig. 10 versus the number $P$ of patterns. [...] Key results are that (i) $N^{*}$ is essentially independent of depth, especially at larger $P$ and (ii) the minimum number of parameters $N^{*}$ to fit the data is significantly smaller than for random data, a difference that seems to increase with $P$.
```

> [!notation]
> - $N$ — the number of parameters of the network, or of its effective degrees of freedom when the two differ.
> - $P$ — the number of training examples.
> - $N^\star$ — the number of parameters at which the loss obtained after training approaches zero as $N$ is increased: the location of the transition; for smaller $N$ the loss stalls at a positive value.
> - $\Delta$ — the overlap of one training example, $\varepsilon$ minus the label times the output.
> - $\varepsilon$ — the margin the [[Hinge loss]] asks of every example.
> - $\gamma$ — the exponent of the power law of the gap distribution.

## Method

The source runs several simulations at fixed $P$ with networks of different sizes and keeps the lowest $N$ at which all patterns are still classified correctly, for depths $L = 1, 3, 5$ with the width varied to control the size. The Hessian spectra and the gap distribution are measured as for the random data.

## Remarks

The source is careful that the difference in the gap exponent may not be significant, and that the behaviour of $N^\star$ as $P \to \infty$ for structured data could be sub-linear or finite rather than linear. How the data structure affects the location of the transition is left open.
