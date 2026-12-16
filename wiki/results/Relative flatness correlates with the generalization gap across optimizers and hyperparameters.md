---
type: result
summary: Across 110 LeNet5 minima on CIFAR-10 from varied optimizers and hyperparameters, relative flatness correlates more strongly with the generalization gap than the Hessian trace and several other measures.
rigor: empirical
provenance: published
source: "[[petzka2021relative]]"
locator: "Section 6, Figure 5 and Appendix C.2"
assumes: ["[[CIFAR-10]]", "[[Varied training algorithms and batch sizes]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [objective, regime]
quantity: ["[[Relative flatness]]"]
about: ["[[Flat minima]]"]
review: draft
---

LeNet5 is trained on CIFAR-10 until convergence across a grid of optimizers (SGD, Adam and RMSProp), mini-batch sizes, learning rates and random initializations, producing $110$ local minima. For each minimum the source computes [[Relative flatness]] at the penultimate layer and compares its correlation with the generalization gap to the correlations of the trace of the loss Hessian, the Fisher-Rao norm, a PAC-Bayes flatness measure and the weight norm. Relative flatness has the highest correlation of the measures compared (Figure 5). After layerwise reparameterizations of the trained networks, relative flatness and the Fisher-Rao norm are unchanged while the correlation of the other measures declines substantially (Figure 7 and Appendix C.2).

```quote
Relative flatness correlates with generalization: We validate the correlation of relative flatness to the generalization gap in practice by measuring it for $110$ different local minima—achieved via different learning setups, such as initialization, learning rate, batch size, and optimization algorithm—of LeNet5 [19] on CIFAR10 [18]. We compare this correlation to the classical Hessian-based flatness measures using the trace of the loss-Hessian, the Fisher-Rao norm [21], the PACBayes flatness measure that performed best in the extensive study of Jiang et al. [14] and the $L_{2}$-norm of the weights.
The results in Fig. 5 show that indeed relative flatness has higher correlation than all the competing measures.
```

## Method

The networks are LeNet5 trained on CIFAR-10 with mini-batch sizes in $\{64, 128, 256, 512, 1024\}$, learning rates in $\{0.0001, 0.02, 0.05\}$, SGD, Adam and RMSProp, and $10$ random initializations per setup; only converged combinations are kept, giving $110$ minima. Relative flatness is computed at the penultimate layer of each minimum and compared with the [[Generalization gap (definition)|generalization gap]] (the difference between expected test risk and empirical training risk, estimated from test error and empirical training error), alongside the Hessian trace, the Fisher-Rao norm, a PAC-Bayes flatness measure and the weight norm. Layerwise reparameterizations with random factors in $[5,25]$ are applied to test invariance.

## Remarks

- The comparison is on one architecture and one dataset, although it varies the optimizer and hyperparameters across the $110$ minima.
- The source's theoretical generalization result requires representative data and approximately locally constant labels in feature space; it states that flatness need not correlate with generalization when labels are not locally constant.
