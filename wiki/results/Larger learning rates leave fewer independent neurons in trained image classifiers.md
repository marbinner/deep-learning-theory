---
type: result
summary: "In a VGG-16 on CIFAR-10 and a ResNet-18 on CIFAR-100, both with GELU, many neurons of some layers end up vanishing or nearly identical, and larger learning rates typically leave fewer distinct ones."
rigor: empirical
provenance: published
source: "[[chen2023stochastic]]"
locator: "Section 5, Figures 3, 4, 9 and 10; Section 6, Figure 6; Appendix J"
assumes: ["[[CIFAR-10]]", "[[CIFAR-100]]", "[[GELU]]", "[[SGD with constant momentum and weight decay]]"]
unreported: [initialization, objective]
shows: ["[[Low-rank bias]]"]
uses: ["[[Invariant set of stochastic gradient descent]]"]
architectures: ["[[Convolutional networks]]"]
about: ["[[Stochastic collapse]]", "[[Implicit regularization of SGD]]"]
review: draft
---

Train a VGG-16 on [[CIFAR-10]] and a ResNet-18 on [[CIFAR-100]] with stochastic gradient descent, with [[GELU]] in place of ReLU, for $10^5$ steps. After training, remove the neurons of a layer whose incoming and outgoing weights are below 10% of the largest norm in the layer. Group the others: two neurons count as the same if the difference of their incoming and outgoing weights is below 10% of their norms. The number of groups, divided by the number of neurons, is the fraction of independent neurons of the layer.

- **Clusters.** Some layers contain large groups of nearly identical neurons, equal in both their incoming and their outgoing weights. Other layers contain almost none.
- **Learning rate.** For learning rates 0.01, 0.02, 0.05 and 0.1, a larger rate typically gives a smaller fraction, though not in every layer and not for every pair of rates. In the VGG-16 the effect is strong from the eighth layer on. There the fraction is about 0.6 to 0.9 at rate 0.01, and mostly below 0.4 at the larger rates. In the ResNet-18 most layers stay close to 1.
- **Label noise.** Replacing a share of the labels by wrong ones at every step, at a fixed learning rate and for $10^6$ steps, also lowers the fraction in many layers.
- **Batch size.** The fraction does not change in one direction with the batch size. In the VGG-16 the smallest batches, of 32 examples, leave almost all neurons independent.
- **Longer training at a large rate.** After 40,000 steps at rate 0.1 the fraction is lower than after 10,000. If the rate is then cut to 0.01, the final test accuracy is higher for the later cut, although training loss and test accuracy had levelled off before the first one.

```quote
We found that increased learning rates typically intensify the stochastic attraction to invariant sets by reducing the number of independent neurons (Fig. 4). [...] Surprisingly, we noticed that unlike learning rate effects, changes in batch size produce complex shifts in the number of independent neurons.
```

## Method

Empirical, Sections 5 and 6 and Appendix J. The networks were trained with momentum 0.9, weight decay 0.0005 and standard data augmentation. The VGG-16 has no batch normalization and no dropout. The results for learning rates, label noise and batch sizes are averages over four runs, and those for the learning rate drop over eight. The values of the fraction above are read off Figures 4 and 10. How close two equal neurons have to be is not quite clear. The text says 10% of their norms. For Figure 3, Appendix J gives the threshold $0.1$ for the distance $2\lVert\omega_i-\omega_j\rVert^2/(\lVert\omega_i\rVert^2+\lVert\omega_j\rVert^2)$ of Section 5, which would allow a difference of about 30%.

> [!notation]
> - $\omega_i$ — the incoming and outgoing weights of neuron $i$ of a layer, in one vector.

## Remarks

- **What the sets have to do with it.** Vanishing neurons and equal neurons are the invariant sets of [[Dead and duplicated neurons stay so under every minibatch step]]. The source takes the clusters as evidence that the noise draws the weights towards them.
- **Weight decay is not separated from noise.** Weight decay shrinks a neuron that the loss does not need, with or without noise. All runs used it, and the source reports none without it or without minibatch noise. So the runs show that neurons vanish and merge. They do not show how much of this the noise does. This is a reading of this note.
- **The batch size does not follow the theory.** In [[Gradient noise makes an invariant point attractive when half its curvature outweighs the negative curvature of the loss|the diffusion model]] the learning rate and the batch size enter through their ratio, so a smaller batch should act as a larger learning rate. The source conjectures that sampling without replacement and random data augmentation cause the difference (Figure 10).
- The condition for equal neurons in a network with residual connections is stricter, and the source connects the changes from layer to layer in the ResNet-18 with this.
- The link between fewer neurons and better test accuracy is a correlation over the time of the learning rate drop.
