---
type: result
summary: In a VGG network on CIFAR-10, the change in a layer's gradient caused by updates to the preceding layers is no smaller with batch normalization than without it.
rigor: empirical
provenance: published
source: "[[santurkar2018how]]"
locator: "Section 2.2, Figure 3"
assumes: ["[[CIFAR-10]]", "[[Stochastic gradient descent (definition)]]"]
unreported: [objective, regime]
architectures: ["[[Convolutional networks]]"]
about: ["[[Normalization layers]]", "[[Loss landscape]]"]
review: draft
---

The paper measures internal covariate shift as follows: for a layer, take the gradient of the loss with respect to its parameters at a step, and compare it with the gradient of the same layer after the preceding layers have been updated, by the cosine angle between the two gradients and by their Euclidean distance. A shift of zero is a cosine angle of one and a distance of zero.

In a VGG-like network trained on [[CIFAR-10]] by [[Stochastic gradient descent (definition)|stochastic gradient descent]], with and without batch normalization, the network with batch normalization shows a shift that is similar to, or larger than, that of the network without it. The network with batch normalization nevertheless reaches a lower training loss and a higher accuracy.

```quote
For a layer we measure the cosine angle (ideally $1$) and $\ell_{2}$-difference of the gradients (ideally $0$) before and after updates to the preceding layers (see Definition 2.1). Models with BatchNorm have similar, or even worse, internal covariate shift, despite performing better in terms of accuracy and loss. (Stabilization of BatchNorm faster during training is an artifact of parameter convergence.)
```

## Method

The network is a VGG-like convolutional network on CIFAR-10, trained by stochastic gradient descent for 15,000 steps with a batch size of 128 and a fixed learning rate of 0.1, without data augmentation, and with standard Glorot initialization (Appendix A.1). The measurement is made throughout training, for layers at the same depth in the two networks, and the paper plots its evolution. The paper reports a test accuracy of 83% with batch normalization and 80% without it. It repeats the measurement on a 25-layer deep linear network on synthetic Gaussian data, trained by full-batch gradient descent, in Figure 3(b).

## Remarks

- The result is about the shift as the paper defines it, not about the stability of the mean and variance of the layer inputs. The paper measures that stability too, in Figure 1(c), and reports that the difference between the two networks is marginal.
- The paper also injects time-varying noise with a non-zero mean and non-unit variance after the batch-normalization layers, which makes the layer-input distributions unstable, and reports that training performance is almost unchanged (Section 2.1). Adding the same noise to the network without batch normalization prevents it from training.
- This result is why the paper looks for another explanation of batch normalization. It is not a claim that no notion of covariate shift is reduced; the paper's own definition is the one measured here.
