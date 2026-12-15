---
type: result
summary: For convolutional networks on MNIST and CIFAR-10, the rank correlation between the influence estimate and retraining falls as the network gets deeper, and is low in the deepest networks.
rigor: empirical
provenance: published
source: "[[basu2021influence]]"
locator: "Section 5.3, Table 1; Section 7"
assumes: ["[[MNIST]]", "[[CIFAR-10]]", "[[Ridge penalty on the weights]]"]
unreported: [algorithm, initialization]
quantity: ["[[Influence function estimate of leave-one-out influence]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

The source trains each architecture twice, once with a [[Ridge penalty on the weights|weight decay]] of $0.001$ and once without one, and the weight decay is a condition of the correlations below rather than a property of every run. For [[Convolutional networks|convolutional networks]] trained on [[MNIST]] and [[CIFAR-10]], the Spearman rank correlation between the [[Influence function estimate of leave-one-out influence|influence estimate]] and the change in the test loss when a training example is removed and the model retrained falls as the network gets deeper. The numbers below are the with-weight-decay runs, which the source uses for its main comparison. In the source's Table 1 on [[MNIST]] the correlation for the test example with the highest loss is $0.87$ for the small convolutional network and $0.22$ for ResNet-50; at the median of the test-loss distribution the small network gives $0.82$ and ResNet-50 $0.19$. On [[CIFAR-10]] ResNet-50 gives $0.22$ and $0.09$.

The weight decay matters, and the source says so. On the small feed-forward network of its Iris experiment the Spearman correlation falls from $0.97$ with weight decay to $0.508$ without it (Section 5.1). On CIFAR-10 the source's text reports that the correlations at the highest-loss test example are "above 0.6 for a majority of the network architectures" and that "even architectures trained without weight-decay regularization have highly significant correlation estimates"; no single cell of Table 1 reaches $0.6$, so the first sentence is the source's own summary and not a reading of the table. The source concludes that the estimates are fairly accurate in shallow architectures such as the small convolutional network and LeNet, and often erroneous in very deep and wide ones such as ResNet-50.

```quote
From Table 1, we observe that for the test-point with the highest loss, the influence estimates in the small CNN and LeNet architectures (trained with the weight-decay regularization) have high qualities. [...] As the depth of the network increases, we observe a consistent decrease in quality of influence estimates. [...] In general, we have observed that influence estimates are fairly accurate in shallow architectures such as small CNN(Koh & Liang, 2017) and LeNet, while in very deep and wide architectures such as ResNet-50, the estimates are often erroneous.
```

## Method

The estimate is the first-order one of [[Influence function estimate of leave-one-out influence]], computed with the exact Hessian for the Iris network and with a stochastic estimate of the inverse-Hessian vector product for the large networks (Sections 5.1 and 9.6). The ground truth is the change in test loss after retraining the trained model for 6% of the steps used for the original training. Accuracy is the Pearson and Spearman correlation over the 40 training examples with the largest estimated influence for the two chosen test examples, one with the highest test loss and one at the median of the test-loss distribution. The architectures are a small convolutional network with 2,600 parameters, LeNet with about 44,000, VGG13, VGG14, ResNet-18 and ResNet-50; MNIST and CIFAR-10 are at their standard sizes. Each architecture is trained with a weight decay of 0.001 and, in the columns of Table 1 marked "Without Decay", without one; the small convolutional network is not run on CIFAR-10, because its test accuracy there is poor. The source also trains a depth-one, width-five feed-forward network on Iris to convergence with full-batch gradient descent and reports the same decrease with depth there.

## Remarks

- The source's finding is an observation over its architectures and datasets, not a theorem about depth. It does not claim that every deep network gives poor estimates: the small convolutional network of [[koh2017understanding]], which the source counts among the shallow architectures, is one network whose estimates it reports as accurate.
- The source reports that the correlation also falls as the network gets wider, from 0.82 to 0.56 when the width goes from 8 to 50 in the Iris experiment (Section 5.1).
- The source gives the rise of the largest Hessian eigenvalue with depth as a partial explanation, and says that precise reasons for the differences across architectures are difficult to establish (Sections 5.1 and 5.3).