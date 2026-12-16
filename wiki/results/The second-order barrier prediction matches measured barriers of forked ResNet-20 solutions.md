---
type: result
summary: "For ResNet-20 on CIFAR-10 forked at different epochs, the second-order barrier prediction falls in the same ballpark as the measured final barrier, even though the sibling distance is large."
rigor: empirical
provenance: published
source: "[[singh2024landscaping]]"
locator: "Section 3 and Figure 5"
about: ["[[Onset of linear connectivity]]", "[[Linear mode connectivity]]"]
uses: ["[[The loss barrier between two forked solutions is second order in their distance]]", "[[Error barrier]]"]
assumes: ["[[CIFAR-10]]", "[[Stochastic gradient descent with momentum]]"]
architectures: ["[[Convolutional networks]]"]
quantity: ["[[Error barrier]]"]
unreported: [initialization, objective]
review: draft
---

For ResNet-20 trained on [[CIFAR-10]] with [[Stochastic gradient descent with momentum|SGD with momentum]], the source compares the final barriers predicted by its second-order expansion, [[The loss barrier between two forked solutions is second order in their distance]], with the barriers measured between the final child networks forked at different epochs of the parent trajectory. The predicted barriers fall in the same ballpark as the measured barriers, even though the distance between the siblings is significant and the paper says that higher-order terms should enter there. In the additional results of Appendix B.4.2, the source reports that both the Hessian term and the parameter distance are important to model the barrier closely (Section 3).

```quote
Next, in Figure 5(a)(a) we compare the fidelity of our barrier predictions with what is observed empirically. We find that these predictions fall in decent ballpark of the actual barriers, even though the distance between the models under consideration is significant as evident from 5(a)(b), and where the higher-order terms should come into the picture.
```

## Method

The source trains ResNet-20 on CIFAR-10 following the setup of [[frankle2020linear]]: 160 epochs, initial learning rate 0.1 divided by 10 at epochs 80 and 120, weight decay $10^{-4}$, batch size 128 and momentum 0.9 (Appendix B.1). It forks the parent trajectory at different epochs, trains the children to convergence with different samples of SGD noise, computes the predicted barrier from the sibling distance and the Hessians at the final child parameters, and compares it with the measured barrier along the straight line between the final children. The source does not state the initialization distribution or name the training loss, so `initialization` and `objective` are listed as unreported.

## Remarks

- The result is empirical, and the expansion is not a bound: it is second order in the sibling distance with a cubic remainder. The comparison is on one architecture, ResNet-20 on CIFAR-10.
- The prediction uses quantities of the final child networks, the Hessians at both endpoints and the distance between them, so it is not a predictor computable at the fork step before the children are trained.
