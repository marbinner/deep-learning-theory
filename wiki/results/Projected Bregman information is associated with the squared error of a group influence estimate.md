---
type: result
summary: In the MNIST multilayer perceptron and CIFAR-10 ResNet9 settings, projected Bregman information is positively rank-associated with the squared error of the standard group influence estimate.
rigor: empirical
provenance: published
source: "[[choi2026groups]]"
locator: "Section 5.2, Figure 2; Appendix D.1, Table 5"
assumes: ["[[MNIST]]", "[[CIFAR-10]]", "[[Group influence measured against the proximal Bregman response function]]"]
unreported: [initialization]
uses: ["[[Projected Bregman information of a group]]", "[[Effect of removing a group of training examples]]"]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
about: ["[[Influence functions and data attribution]]"]
review: draft
---

In two settings of [[choi2026groups]], an MNIST [[Multilayer perceptron]] and a CIFAR-10 ResNet9, the [[Projected Bregman information of a group|projected Bregman information]] of a removal group is positively rank-associated with the squared error of the standard additive [[Effect of removing a group of training examples|group influence estimate]] against the nonlinear PBRF change. The median query-wise Spearman correlation across 100 removal groups at a removal ratio of 1% is 0.701 on MNIST and 0.525 on CIFAR-10 (Appendix D.1, Table 5).

```quote
BI characterizes dispersion omitted by the centroid representation, but its association with nonlinear approximation error is an empirical question. [...] Figure 2 shows a positive rank association between projected BI and squared GI error in all three settings.
This result empirically links the dispersion omitted by the centroid representation to GI approximation error.
```

## Method

The MNIST model is a ReLU multilayer perceptron with layer sizes 784–512–256–10, trained by Adam for 30 epochs at learning rate $10^{-3}$ and batch size 256, then refined by full-batch L-BFGS. The MNIST loss is mean cross-entropy and its objective adds $\frac12 10^{-4}\lVert\theta\rVert^2$; Appendix C.2 does not state the ResNet9 loss. The CIFAR-10 model is a Myrtle/DAWNBench ResNet9 trained by Nesterov SGD for 24 epochs at batch size 512 and momentum 0.9 with weight decay $5\times 10^{-4}$, followed by full-batch L-BFGS refinement. The training sample sizes are 60,000 and 50,000 (Appendix C.2). For each dataset the original model is fixed, 100 removal groups of 1% are sampled uniformly without replacement (groups may overlap), and 100 held-out test examples are used as queries. The reference loss change for each group is obtained by numerically minimizing the nonlinear proximal Bregman response function objective with the full-training-set damped generalized Gauss-Newton matrix and proximal ridge (Tables 3 and Section 5.1). For each fixed query, the source computes the Spearman correlation across the 100 groups between the summed projected Bregman information and the squared error of the standard group influence estimate, then reports the median over the 100 queries (Section 5.2, Appendix D.1). The quoted passage reports all three models of the source; this note states the two whose datasets and architectures have pages in the wiki.

## Remarks

- The association is empirical and measured at the removal ratios and models of Section 5; the source gives no bound for a particular group or model. In its Table 5 the median correlation falls with removal ratio, from 0.701 at 1% to 0.121 at 50% on MNIST and from 0.525 to 0.145 on CIFAR-10.
- The source says this association is an empirical question and is not a consequence of the Bregman centroid identity (Section 3.2 and Appendix A).
