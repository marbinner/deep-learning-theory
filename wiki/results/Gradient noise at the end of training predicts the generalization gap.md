---
type: result
summary: In 2,187 CIFAR-10 networks, the variance of per-example gradients at the end of training is positively rank-correlated with the generalization gap within every hyperparameter axis.
rigor: empirical
provenance: published
source: "[[jiang2020fantastic]]"
locator: "Section 4.4 and Table 4"
assumes: ["[[CIFAR-10]]", "[[Cross-entropy loss]]", "[[Training stops at a fixed cross-entropy]]", "[[Trained by momentum SGD, Adam or RMSProp]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization]
about: ["[[Empirical evaluation of generalization measures]]"]
review: draft
---

In the pool of 2,187 convolutional networks on [[CIFAR-10]] with seven hyperparameters varied, stopped at a training cross-entropy of $0.01$, let $\tau$ be Kendall's rank correlation between a generalization measure and the generalization gap over all pairs of models of the pool, and $\Psi$ the same correlation within each hyperparameter axis averaged over the seven axes. The source reports:

- The variance over training examples of the per-example gradient at the end of training, when the cross-entropy is about $0.01$, has $\tau = 0.311$ and $\Psi = 0.292$, and is positive within every one of the seven axes.
- The same variance after one pass over the data has $\tau = 0.070$ and $\Psi = 0.098$, and is negative within the depth axis, where it is $-0.517$.
- The number of iterations taken to reach a training cross-entropy of $0.1$ has $\tau = -0.264$ and $\Psi = -0.279$: a longer initial phase accompanies a smaller gap.
- The number of iterations from a cross-entropy of $0.1$ to $0.01$ has $\tau = -0.088$ and $\Psi = -0.016$.

```quote
Towards the end of the training, the variance of the gradients also captures a particular type of “flatness” of the local minima. This measure is surprisingly predictive of the generalization both in terms of $\tau$ and $\Psi$, and more importantly, is positively correlated across every type of hyperparameter. To the best of our knowledge, this is the first time this phenomenon has been observed.
```

> [!notation]
> - $\tau$ — Kendall's rank correlation between a generalization measure and the generalization gap over all pairs of models of the pool.
> - $\Psi$ — the granulated Kendall coefficient: $\tau$ computed within one hyperparameter axis and averaged over the seven axes.

## Method

Each quantity is computed on every model of the CIFAR-10 pool of [[The spectral norm bound anti-correlates with the generalization gap]]. The gradient noise is the variance over the training examples of the gradient of the loss on one example, $\operatorname{Var}_{(x,y) \in S}\big(\nabla_\theta \ell(f_\theta(x), y)\big)$, at the end of training or after one pass over the data (Appendix C.4, Eqs. 65 and 66). The two iteration counts are the number of optimizer steps from initialization to a cross-entropy of $0.1$, and the number of steps from $0.1$ to $0.01$ (Section 4.4). $\tau$ and $\Psi$ are defined in Section 2.2 of the source, and the numbers are its Table 4.

## Remarks

- The source writes that it finds the final gradient noise surprising: it says that to its knowledge this is the first time the phenomenon was observed, and offers a reading in which a larger learning rate that remains stable implies smaller minibatch-gradient noise (Section 4.4).
- The word "predicts" in the title is the rank correlation the source measures, not a claim that the noise causes the gap; the study is correlational throughout.
- The source reports that the initial phase is negatively correlated with the speed of optimization in both $\tau$ and $\Psi$, and reads this as the difficulty of the initial phase benefiting generalization, while the later phase from $0.1$ to $0.01$ shows no correlation (Section 4.4).
- The initialization is not reported by the source.