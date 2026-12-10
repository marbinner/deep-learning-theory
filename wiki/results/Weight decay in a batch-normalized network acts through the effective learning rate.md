---
type: result
summary: In batch-normalized convolutional networks on CIFAR-100 trained with SGD or Adam, most of the generalization benefit of weight decay is reproduced by matching its effective learning rate instead.
rigor: empirical
provenance: published
source: "[[zhang2019three]]"
locator: "Section 4.1, Figure 4"
assumes: ["[[CIFAR-100]]", "[[Batch normalization (definition)]]", "[[Stochastic gradient descent (definition)]]", "[[Adam]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization, objective, regime]
about: ["[[Weight decay]]"]
review: draft
---

Train a convolutional network with [[Batch normalization (definition)|batch normalization]] on CIFAR-100 with [[Stochastic gradient descent (definition)|stochastic gradient descent]] or [[Adam]], and choose the learning rate and the decay coefficient by a grid search on a held-out validation set. In these experiments most of the generalization benefit of the [[Weight decay (definition)|weight decay]] came from the layers with batch normalization, whose function the decay cannot constrain, and the benefit was reproduced without any decay by rescaling the weights after every epoch to the norms that the decayed network had:

- Whether the decay was applied to the top, fully connected layer made little difference; whether it was applied to the remaining, batch-normalized layers explained most of the generalization effect.
- A network trained without decay, with every layer rescaled at the end of each epoch to the norm of the corresponding layer of the decayed network, closed almost all of the gap to the decayed network; adding the decay on the top layer as well closed it.

The rescaled network has the same weights up to a per-layer factor, so it computes the same function as the network without decay, and the step it takes on its normalized weights is larger than that network's, because the rescaling lowers the norm that divides the learning rate. That is the identity that [[Weight decay raises the effective learning rate of a scale-invariant layer]] states.

```quote
We further tested this hypothesis using a simple experimental manipulation. Specifically, we trained a BN network without weight decay, but after each epoch, rescaled the weights in each layer to match that layer’s norm from the corresponding epoch for the network with weight decay. This rescaling does not affect the network’s predictions, and is equivalent to setting the effective learning rate to match the second network. As shown in Figure 4, this effective learning rate transfer scheme ( wn-conv) eliminates almost the entire generalization gap; it is fully closed by also adding weight decay to the top layer ( wd-fc+wn-conv). Hence, we conclude that for BN networks trained with SGD or Adam, weight decay achieves its regularization effect primarily through the effective learning rate.
```

## Method

The experiments behind this result are on CIFAR-100 with ResNet32, whose convolutional layers the source widens by a factor of four. It trains at batch size 128 for 200 epochs, decaying the learning rate by a factor of ten every 60 epochs, and selects the learning rate and the decay coefficient by a grid search on a held-out validation set of 5,000 examples (Appendix A). Figure 2 shows the test accuracy over training for the decay applied to all layers, to the convolutional layers, to the top layer and not at all, with SGD and with Adam; Figure 3 records the effective learning rate of the first layer over training; Figure 4 shows the transfer experiment with SGD. The paper reports neither the initialization nor the loss it minimizes. The paper's comparison of SGD, Adam and K-FAC across datasets and networks in its Section 3 is a different set of runs, and this result is stated only for the runs above.

## Remarks

- The result is an observation on one family of networks and one image dataset. The source says that it has focused on SGD in the section and that it observed similar behaviour with Adam, and it says that more analysis is needed to know how broadly each of its three mechanisms applies.
- "Most" is the paper's word: the decay on the batch-normalized layers explained most, and not all, of the effect, which is why the transferred effective learning rate leaves a residual gap that adding the decay on the top layer closes.
- The measurement is of test accuracy, not of the effective learning rate itself, which the source also records over training in its Figure 3.
