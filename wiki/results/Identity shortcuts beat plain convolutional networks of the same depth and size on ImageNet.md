---
type: result
summary: On ImageNet, the same plain convolutional network with identity shortcuts added at the same depth, width and number of parameters trains to a lower error, and its error falls as the depth grows from 18 to 34 layers.
rigor: empirical
provenance: published
source: "[[he2016deep]]"
locator: "Section 4.1, Table 2 and Figure 4"
assumes: ["[[ImageNet]]", "[[Cross-entropy loss]]", "[[Stochastic gradient descent with momentum]]"]
unreported: [initialization, regime]
architectures: ["[[Convolutional networks]]"]
review: draft
---

Add a shortcut to every pair of $3\times 3$ convolutional layers of a plain network on [[ImageNet]], carrying its input straight to the addition after them and adding no parameter, and the network of the same depth, width and number of parameters trains better. The 34-layer network with identity shortcuts has a top-1 error of $25.03\%$ against $28.54\%$ for the plain 34-layer network, $3.5$ points lower, and against $27.94\%$ for the plain 18-layer one; the 18-layer residual network is as accurate as the plain 18-layer one and converges faster; and the error of the residual networks falls with depth, which the plain ones do not do ([[he2016deep]], Table 2 and Figure 4).

Two details of the comparison matter. The shortcuts are parameter-free wherever the width does not change, so the residual network and its plain counterpart have the same number of parameters; where the width does change the shortcut may carry a linear projection, and the three choices of projection the source tries all beat the plain network, with only small differences among them (Table 3). And the residual function has to hold two or three layers: a residual function of a single layer makes the block $y = W_1 x + x$, which the source reports as showing no advantage (Section 3.2).

```quote
We have three major observations from Table 2 and Fig. 4. First, the situation is reversed with residual learning – the 34-layer ResNet is better than the 18-layer ResNet (by 2.8%). [...] Second, compared to its plain counterpart, the 34-layer ResNet reduces the top-1 error by 3.5% (Table 2), resulting from the successfully reduced training error (Fig. 4 right vs. left). [...] Last, we also note that the 18-layer plain/residual nets are comparably accurate (Table 2), but the 18-layer ResNet converges faster (Fig. 4 right vs. left).
```

## Method

The residual networks are the plain nets of Figure 3 (middle) of the source with a shortcut added to each pair of $3\times3$ filters, trained on the 1.28 million training images of [[ImageNet]] for up to $60\times10^4$ iterations at a mini-batch size of 256, learning rate from 0.1 divided by 10 when the error plateaus, momentum 0.9, weight decay 0.0001, batch normalization after every convolution, no dropout, and 10-crop testing for the comparison.

## Remarks

- Every network here is trained with batch normalization and a weight decay of 0.0001, so the comparison is not one at [[No explicit regularization]]; the source says the shortcut adds no parameter and no computation, and it does not test what the shortcut does to the objective.
- The gains are measured at the two depths the source tried, on one data set, with one schedule of hyperparameters. The source reports no confidence intervals for it. The same comparison on [[CIFAR-10]], at five depths from 20 to 110 layers, is [[Identity shortcuts beat plain networks of the same depth and size]].
- The source explains the gain as a reformulation that is easier to optimize, and its evidence for that is the size of the learned residual functions ([[The responses of the residual functions of a trained residual network are small]]) and the conjecture [[Deep plain networks have exponentially low convergence rates]]. Nothing here is a theorem.
- The 18-layer comparison shows what the shortcut buys when the plain network is not yet in trouble: the same accuracy, reached faster.
