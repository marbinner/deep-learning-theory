---
type: result
summary: "On Boolean spurious features, a two-layer network trained online by batch SGD with cross-entropy needs more epochs to learn the core feature when the spurious feature is simpler and when the correlation is stronger."
rigor: empirical
provenance: published
source: "[[qiu2024complexity]]"
locator: "Section 3, finding R1 and Figure 3"
assumes: ["[[Boolean spurious feature dataset]]", "[[Online batches from the data distribution]]", "[[Cross-entropy loss]]", "[[PyTorch default uniform initialization]]"]
models: ["[[Two-layer network]]"]
architectures: ["[[Multilayer perceptron]]"]
unreported: []
about: ["[[Learning order from the data distribution]]"]
review: draft
---

On the Boolean spurious feature data of [[Boolean spurious feature dataset]], with a two-layer ReLU network of width 100 trained by batch stochastic gradient descent with the [[Cross-entropy loss|cross-entropy loss]] in the online setting, the number of epochs needed to reach $0.95$ core correlation increases when the spurious feature is simpler and when the correlation strength is larger. The dependence on the complexity of the spurious feature is U-shaped: lower-complexity spurious features slow convergence, and even a spurious feature close to the core feature in complexity slows it. The source also reports that the learning time is relatively insensitive to the correlation strength until a threshold, after which the required time jumps sharply, and that slower core-feature convergence leads to poorer performance on limited-size datasets.

```quote
#### (R1) Simpler spurious features and higher correlation strength slow down the convergence rate of core feature learning

(Figure 3). We observe a concave U-shaped phenomenon in the relationship between the complexity of spurious features and convergence time, where lower complexity features slow down convergence. Remarkably, even when the spurious feature approaches the complexity of the core feature, the model’s performance is still adversely affected by its presence. Additionally, we find that slower convergence in learning the core feature leads to poorer overall performance on limited-size datasets (see Table C.2.1). This suggests that the existence of a spurious feature impact the sample complexity required for learning the core feature.
```

## Method

The core correlation of a network $h$ with a feature $f$ is measured by $\mathbb{E}_{x \sim \mathcal{D}_{\mathrm{unif}}}[f(x)\,\operatorname{sgn}(h(x))]$, where $f$ is either the core or the spurious feature and the average is over the uniform distribution on the hypercube. The bars of Figure 3 report the number of epochs to reach $0.95$ core correlation over 30 repetitions, with the zero-degree bar giving the epochs when the spurious correlation is absent (correlation strength $0.5$). The experiments use a two-layer network of width 100, batch size 64, learning rate $10^{-4}$, momentum $0.5$, no weight decay and 10,000 samples per epoch, trained online (Appendix C.1 and Table 1). The source states that the networks were initialized from a uniform distribution using PyTorch's default, without giving the bounds or scale of that distribution (Appendix C.1).

> [!notation]
> - $h$ — the trained network, viewed as a function of the input.
> - $\operatorname{sgn}$ — the sign function, which is $+1$ on positive inputs and $-1$ on negative ones.

## Remarks

- The measurement is empirical and on the source's Boolean datasets with one architecture and optimizer; the source does not give a formula for the convergence time in terms of the data distribution.
- The source explains the threshold in correlation by two mechanisms: the gradient signal of a simpler feature can exceed that of the core feature only when the correlation exceeds a threshold, and at high correlation the learned spurious neurons are harder to unlearn (Section 3).
- The source reports in R1 that even correlation strength $0.99$ eventually yields a perfect fit to the core function (footnote 5).
