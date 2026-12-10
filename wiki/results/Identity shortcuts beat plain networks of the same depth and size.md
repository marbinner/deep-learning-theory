---
type: result
summary: On CIFAR-10, the same convolutional network with identity shortcuts added trains to a lower error than the plain network of the same depth, width and number of parameters, and its error falls as the depth grows from 20 to 110 layers.
rigor: empirical
provenance: published
source: "[[he2016deep]]"
locator: "Section 4.2, Table 6 and Figure 6 middle"
assumes: ["[[CIFAR-10]]", "[[Cross-entropy loss]]", "[[Stochastic gradient descent with momentum]]"]
uses: ["[[Residual connection]]"]
unreported: [initialization, regime]
architectures: ["[[Convolutional networks]]"]
about: ["[[Residual connections]]"]
review: draft
---

Add a shortcut to every pair of $3\times 3$ convolutional layers of a plain network, carrying its input straight to the addition after them and adding no parameter, and the network of the same depth, width and number of parameters trains better. On [[CIFAR-10]] the test error of the residual networks falls with depth from $8.75\%$ at 20 layers to $6.43\%$ at 110 layers, where the plain networks stop improving and then get worse ([[he2016deep]], Table 6 and Figure 6 middle); the source says of this that its ResNets "manage to overcome the optimization difficulty and demonstrate accuracy gains when the depth increases".

Two details of the comparison matter. The shortcuts are parameter-free wherever the width does not change, so the residual network and its plain counterpart have the same number of parameters; where the width does change the shortcut may carry a linear projection, and the three choices of projection the source tries all beat the plain network, with only small differences among them (Table 3). And the residual function has to hold two or three layers: a residual function of a single layer makes the block $y = W_1 x + x$, which the source reports as showing no advantage (Section 3.2).

```quote
Fig. 6 (middle) shows the behaviors of ResNets. Also similar to the ImageNet cases (Fig. 4, right), our ResNets manage to overcome the optimization difficulty and demonstrate accuracy gains when the depth increases.
```


## Method

The residual networks are the plain nets of Figure 3 (middle) of the source with $k = 3, 5, 7, 9, 18$ blocks and identity shortcuts everywhere, trained on CIFAR-10 for 64,000 iterations at a mini-batch size of 128, learning rate from 0.1 divided by 10 at 32k and 48k iterations, momentum 0.9, weight decay 0.0001 and the augmentation of the source; the 110-layer network warms its learning rate up from 0.01 for about 400 iterations, which the shallower ones do not need. The test errors are those of Table 6 of the source, with data augmentation.

## Remarks

- Every network here is trained with batch normalization and a weight decay of 0.0001, so the comparison is not one at [[No explicit regularization]]; the source says the shortcut adds no parameter and no computation, and it does not test what the shortcut does to the objective.
- The gains are measured at the five depths the source tried, on one data set, with one schedule of hyperparameters. The source runs the ResNet-110 five times and reports a mean of $6.61\%$ with a standard deviation of $0.16$ against the best run of $6.43\%$, and gives no spread for the shallower networks.
- The source explains the gain as a reformulation that is easier to optimize, and its evidence for that is the size of the learned residual functions ([[The responses of the residual functions of a trained residual network are small]]) and the conjecture [[Deep plain networks have exponentially low convergence rates]]. Nothing here is a theorem.
- The same comparison on [[ImageNet]], at 18 and at 34 layers and at the same parameter count, is [[Identity shortcuts beat plain convolutional networks of the same depth and size on ImageNet]].