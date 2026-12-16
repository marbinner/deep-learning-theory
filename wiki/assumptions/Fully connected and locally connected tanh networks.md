---
type: assumption
summary: The smaller-scale experiments use fully connected or locally connected networks without weight sharing, while the ImageNet experiments use only locally connected networks; all use hyperbolic tangent hidden units.
axis: architecture
source: "[[bartunov2018assessing]]"
locator: "Sections 2.2, 3 and 5.2, Table 3"
review: draft
---

The smaller-scale experiments use feed-forward fully connected or locally connected networks without weight sharing, while the ImageNet experiments use only locally connected networks without weight sharing. Every network uses the hyperbolic tangent as the nonlinearity between layers. The source studies locally connected variants in order to compare learning rules without the weight sharing of convolutional networks.

```quote
On a computer, sharing the weights of locally connected units greatly reduces the number of free parameters and this has several beneficial effects on simulations of large neural nets. It improves generalization and it drastically reduces both the amount of memory needed to store the parameters and the amount of communication required between replicas of the same model running on different subsets of the data on different processors. From a biological perspective we are interested in how TP and FA compare with BP without using weight sharing, so both our BP results and our TP and FA results are considerably worse than convolutional neural nets and take far longer to produce. We assess the degree to which BP-guided learning is enhanced by convolutions, and not BP per se, by evaluating learning methods (including BP) on networks with locally connected layers.
[...]
In all networks we used the hyperbolic tangent as a nonlinearity between layers as it was previously found to work better with DTP than ReLUs [21].
[...]
The locally-connected architecture used for the ImageNet experiment was inspired by the ImageNet architecture used in [37].
```

## Remarks

The source says that it compares backpropagation and feedback alignment on locally connected networks, and evaluates a convolutional backpropagation baseline separately in its results. In Table 3 the fully connected column for ImageNet is `–`, so the ImageNet experiments have no fully connected network.
