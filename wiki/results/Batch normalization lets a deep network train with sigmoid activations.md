---
type: result
summary: On ImageNet, a batch-normalized Inception network with sigmoid activations reaches 69.8% top-1 accuracy, while the same network without batch normalization stays at chance.
rigor: empirical
provenance: published
source: "[[ioffe2015batch]]"
locator: "Section 4.2.2, Figure 3"
assumes: ["[[ImageNet]]", "[[Stochastic gradient descent with momentum]]"]
unreported: [objective, initialization, regime]
architectures: ["[[Convolutional networks]]"]
about: ["[[Normalization layers]]"]
review: draft
---

In the Inception network on [[ImageNet]], with sigmoid activations in place of the rectified linear units, adding [[Batch normalization (definition)|batch normalization]] makes training work: the batch-normalized network reaches 69.8% top-1 validation accuracy, while the network without batch normalization never gets above 1/1000, the accuracy of guessing among the 1000 classes.

```quote
We also verified that the reduction in internal covariate shift allows deep networks with Batch Normalization to be trained when sigmoid is used as the nonlinearity, despite the well-known difficulty of training such networks. Indeed, BN-x5-Sigmoid achieves the accuracy of 69.8%. Without Batch Normalization, Inception with sigmoid never achieves better than $1/1000$ accuracy.
```

## Method

The network is the Inception architecture of Section 4.2, with the $5 \times 5$ convolutions replaced by two consecutive $3 \times 3$ convolutions and 13.6 million parameters, trained on ImageNet with stochastic gradient descent with momentum and a mini-batch of 32. The batch-normalized variant, BN-x5-Sigmoid, uses sigmoid activations and the modifications of Section 4.2.1: an initial learning rate five times that of Inception, dropout removed, the $L_2$ weight penalty reduced by a factor of five, and a learning-rate decay six times faster. The comparison without batch normalization is the same Inception architecture with sigmoid activations, which the paper reports never gets above 1/1000 accuracy.

## Remarks

- The comparison changes the activation function and adds batch normalization together, and the batch-normalized variant also changes the learning rate, dropout, weight decay and the learning-rate decay. The paper does not report a run that isolates the activation function.
- The paper reports the accuracy as a maximum over training, not at a fixed number of steps: the figure lists no number of steps for BN-x5-Sigmoid, while the other variants are compared by the steps they need to reach 72.2% top-1 accuracy.
- The paper attributes the effect to the reduction of internal covariate shift, which [[santurkar2018how]] measures and does not find; the finding stated here is the accuracy, not the explanation.
