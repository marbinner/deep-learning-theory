---
type: result
summary: A 1202-layer residual network on CIFAR-10 reaches a training error below 0.1% with no optimization difficulty, and a test error of 7.93%, worse than the 110-layer network of the same family.
rigor: empirical
provenance: published
source: "[[he2016deep]]"
locator: "Section 4.2, Figure 6 right and Table 6"
assumes: ["[[CIFAR-10]]", "[[Cross-entropy loss]]", "[[Stochastic gradient descent with momentum]]"]
uses: ["[[Residual connection]]"]
unreported: [initialization, regime]
architectures: ["[[Convolutional networks]]"]
about: ["[[Residual connections]]"]
review: draft
---

Stack enough residual blocks to reach 1202 weighted layers on CIFAR-10, with the same architecture and the same training recipe as the 110-layer network of the same family, and training shows no optimization difficulty: the training error falls below $0.1\%$, and the test error is $7.93\%$ (Table 6 of the source), against $6.43\%$ for the 110-layer network and $6.97\%$ for the 56-layer one. The source reads the worse test error at a similar training error as overfitting, and says the 1202-layer network, with 19.4 million parameters, may be unnecessarily large for a data set of 50,000 images.

```quote
Our method shows no optimization difficulty, and this $10^{3}$-layer network is able to achieve training error $<$0.1% (Fig. 6, right). Its test error is still fairly good (7.93%, Table 6). [...] The testing result of this 1202-layer network is worse than that of our 110-layer network, although both have similar training error. We argue that this is because of overfitting.
```


## Method

The network is the CIFAR-10 architecture of Figure 3 (middle) of the source with identity shortcuts, at $k = 200$ blocks and 19.4 million parameters, trained for 64,000 iterations at a mini-batch size of 128 on two GPUs, with a learning rate of 0.1 warmed up from 0.01 for about 400 iterations and then divided by 10 at 32k and 48k iterations, momentum 0.9, weight decay 0.0001, batch normalization after every convolution, no dropout and the augmentation of the source. The training and test errors are read off Figure 6 (right) and Table 6 of the source.

## Remarks

- The point of the experiment is the training error, and the source is explicit that its aim is the behaviour of extremely deep networks and not the state of the art on CIFAR-10. The test error is not a claim about the best network at this size.
- One network, one data set, one recipe, no confidence intervals. The claim of no optimization difficulty is that the training error falls to below $0.1\%$ under the schedule above; the source reports nothing about other schedules or initializations.
- The source uses no maxout and no dropout here on purpose, so this is not a setting at [[No explicit regularization]]: it has a weight decay of 0.0001 and it augments the data.
- The source reports that the 1202-layer network has a worse test error than the 110-layer one at a similar training error and argues that this is overfitting; that depth stops helping generalization here is the wiki's reading.