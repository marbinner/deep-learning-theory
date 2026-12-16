---
type: result
summary: A 15-dimensional subspace extracted by PCA from 30 epochs of SGD training of ResNet8 on CIFAR-10 reaches 85.18 percent test accuracy when training in the subspace from scratch, against 83.84 percent for full-parameter SGD.
rigor: empirical
provenance: published
source: "[[li2023low]]"
locator: "Section 3.3, Table 1 and Figure 2"
assumes: ["[[CIFAR-10]]", "[[Stochastic gradient descent with momentum]]", "[[Dynamic linear dimensionality reduction]]"]
unreported: [initialization, objective]
architectures: ["[[Convolutional networks]]"]
about: ["[[Effective dimension of the training trajectory]]"]
review: draft
---

On [[CIFAR-10]], train a ResNet8 with 78,330 parameters by SGD with momentum $0.9$, learning rate $0.1$ and batch size $128$; the baseline test accuracy is $83.84\%$ averaged over three trials (Section 3.3). Extract a [[Dynamic linear dimensionality reduction|DLDR]] subspace from parameters sampled once per epoch over 30 epochs of this SGD training, set its dimension to $15$, and train the same network from the same initialization by SGD in the projected subspace (P-SGD) with the same hyperparameters. The test accuracy in the 15-dimensional subspace is $85.18\% \pm 0.20$ (Table 1, Figure 2), similar to or better than full-parameter training. The top five principal components of the sampled trajectory hold over $90\%$ of its variance (Section 3.3).

```quote
Next, in the subspace extracting by DLDR, we train the neural networks from scratch. The dimension we set here is 15 and
we use the SGD optimizer in the projected subspace, named as P-SGD. To avoid other affects for fairness, we use the same hyper-parameter setting as regular SGD and start from the same initialization. From Fig. 2, it can be seen that P-SGD quickly surpasses the performance when the DLDR sampling stops (therefore the good performance of P-SGD is not from the passable solution given by the DLDR sampling stage) and reaches an accuracy similar to or even better than regular SGD. Here, the superiority over SGD may come from de-noising (variance reduction) effect of low-dimensional subspace and could be further investigated. Yet at least, it shows that we can effectively train ResNet8 for CIFAR-10 in a subspace with a significantly lower dimensionality, i.e., 15,
which strongly supports our hypothesis that the optimization trajectory can approximately lie in a low-dimensional subspace.
```

## Method

The baseline trains all 78,330 parameters of ResNet8 on CIFAR-10 for 3 trials with SGD, momentum $0.9$, learning rate $0.1$ and batch size $128$, obtaining mean test accuracy $83.84\% \pm 0.34$ (Section 3.3 and Table 1). DLDR samples the parameter vector after every epoch for 30 epochs, centers the samples, takes the top 15 principal directions, and holds that basis fixed while P-SGD trains from the original initialization; P-SGD reaches $85.18\% \pm 0.20$ (Section 3.3 and Table 1). The paper reports that five components hold over $90\%$ of the variance of the sampled trajectory (Figure 2). Section 5.2 trains in a 40-dimensional subspace for 11 architectures on CIFAR-100, and Section 5.3 trains by P-BFGS in a 40-dimensional subspace on CIFAR-10 and CIFAR-100 and a 120-dimensional subspace on ImageNet.

## Remarks

- The paper does not report the loss function used for these runs or the distribution of the random initialization, so those are not recorded in the setting.
- The subspace is chosen from a trajectory produced by earlier training on the same dataset and architecture; the reported test accuracy does not include the description length of the subspace or a generalization bound.
- The paper reports that training in the extracted subspace is also more robust to random label noise than full training on CIFAR-10 (Section 5.4).
