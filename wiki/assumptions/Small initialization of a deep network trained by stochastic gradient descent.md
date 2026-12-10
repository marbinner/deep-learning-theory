---
type: assumption
summary: The deep network is trained by stochastic gradient descent from a small initialization of its intermediate layers, the regime in which feature learning is argued to occur.
axis: [initialization, algorithm]
source: "[[beaglehole2024average]]"
locator: "Section 6 and Appendix D"
review: draft
---

The network is trained by stochastic gradient descent with the intermediate layers initialized at a small scale: the source trains its MLP, VGG and ResNet networks with stochastic gradient descent and initialization scales of $0.2$ to $0.3$ in the intermediate layers, the regime in which the neural feature ansatz holds most consistently and in which feature learning is argued to occur.

```quote
Here, we provide evidence that the DNC mechanism of Deep RFM, i.e., the projection onto the AGOP, is responsible for DNC formation in typical neural networks, such as MLPs, VGG, and ResNet trained by SGD with small initialization. [...] These results are in a regime where the NFA holds with high correlation, with ResNet and MLP having NFA correlations at the end of training (averaged over all layers and seeds) of $0.74\pm 0.17$ and $0.74\pm 0.13$ on CIFAR-10 and MNIST, respectively
```

## Remarks

- The condition names two things that the source's measurement needs together: the optimizer (stochastic gradient descent) and the initialization (small). A run with either alone is outside it.
- The source notes that the equiangular-tight-frame property of the class means (DNC2) was observed in related work in a regime of large initialization, and that in this small-initialization regime the low-rank bias prevents DNC2 outside the final layer; the condition marks where the within-class variability measurement of [[The right singular structure of a layer causes most of the within-class variability collapse in trained networks]] was made.
- The small-initialization regime is one in which the neural feature ansatz holds with the highest correlations reported in [[radhakrishnan2022mechanism]] (Appendix Figs. 10 and 11) and in which feature learning is argued to occur rather than the lazy dynamics of the neural tangent kernel.