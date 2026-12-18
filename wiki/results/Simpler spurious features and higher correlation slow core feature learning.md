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
about: ["[[Learning order from the data distribution]]", "[[Competition between a shortcut and a stable feature]]", "[[Feature discovery under competition]]"]
review: draft
---

On the Boolean spurious feature data of [[Boolean spurious feature dataset]], with a two-layer network of width 100 trained by batch stochastic gradient descent with the [[Cross-entropy loss|cross-entropy loss]] in the online setting, the number of epochs needed to reach $0.95$ core correlation increases when the spurious feature is simpler and when the correlation strength is larger. The dependence on the complexity of the spurious feature is U-shaped: lower-complexity spurious features slow convergence, and even a spurious feature close to the core feature in complexity slows it. The source also reports that the learning time is relatively insensitive to the correlation strength until a threshold, after which the required time jumps sharply, and that slower core-feature convergence leads to poorer performance on limited-size datasets.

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

- The measurement is empirical and on the source's Boolean datasets with one optimizer, batch SGD with the cross-entropy loss; the source reports that networks with more layers share the behaviour (its footnote 4 and Figure 9), and it does not give a formula for the convergence time in terms of the data distribution.
- The source hypothesises two mechanisms for the threshold, not an explanation it establishes: that "the gradient of a spurious feature can only surpass that of the core feature if the spurious correlation exceeds a certain threshold value", and that at high correlation "it becomes significantly more challenging for gradient descent to 'unlearn' spurious neurons" (Section 3).
- The source reports in R1 that even correlation strength $0.99$ eventually yields a perfect fit to the core function (footnote 5).
- The source does not state the activation function of the two-layer network of the experiments: Section 3 and Appendix C.1 give the width, the optimizer and the initialization, and the ReLU appears only in the theoretical analysis of Section 4 and in Appendix B.1.2, which is a separate model.
- On [[Competition between a shortcut and a stable feature]]: in the setting of this result — the [[Boolean spurious feature dataset]] with a [[Two-layer network|two-layer network]] trained [[Online batches from the data distribution|online]] by batch SGD with the [[Cross-entropy loss|cross-entropy loss]] — it measures one direction of the question: the core feature is the one that completely predicts the label and the spurious feature is the easier, less complex one, and the epochs needed to reach $0.95$ core correlation rise when the spurious feature is simpler and when the correlation strength $\mathrm{q}$ is larger, so ease of learning and correlation set how long the trained model takes to rely on the more predictive feature. The measurement is of the time to reach that correlation, not of a position after the training data is fit, and the source reports that the fit is eventually perfect.
- On [[Feature discovery under competition]]: in the setting of this result — the [[Boolean spurious feature dataset]], where the core feature completely predicts the label and the spurious feature is correlated with it but less complex, a [[Two-layer network|two-layer network]] trained [[Online batches from the data distribution|online]] by batch SGD with the [[Cross-entropy loss|cross-entropy loss]] — it measures one direction of the question: the epochs needed to reach $0.95$ core correlation rise when the spurious feature is simpler and when the correlation strength $\mathrm{q}$ is larger, so ease of learning and correlation set how long the trained model takes to rely on the more predictive feature; the measurement is of the time to reach that correlation, and the source reports that the fit is eventually perfect.
