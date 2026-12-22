---
type: result
summary: In a four-layer ReLU network trained one layer at a time on two classes made from CIFAR-10, the layer in training gains overlap with the features of neural low-degree filtering; joint training shows no such steps.
rigor: empirical
provenance: published
source: "[[dandi2026deep]]"
locator: "Section 4.2, Figure 5, and Appendices J.2 and K.1"
assumes: ["[[CIFAR-10]]", "[[Sequential gradient descent on the layers of a deep network with a fixed readout]]"]
uses: ["[[Neural low-degree filtering]]"]
unreported: [initialization, objective]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Feature learning in deep non-linear networks]]"]
review: draft
---

Take the images of [[CIFAR-10]] with two labels, animals against vehicles, and a fully connected ReLU network with four hidden layers of width $1000$, trained on $50{,}000$ images. For each hidden layer, compare two sets of features on held-out images: the projections of the layer's input on the leading singular directions of the layer's weights, and the features that [[Neural low-degree filtering]] selects for that layer. Measure how much of the first span lies in the second, relative to its value at the start.

- When the hidden layers are trained [[Sequential gradient descent on the layers of a deep network with a fixed readout|one after the other]], the overlap grows in steps. The layer that is being trained moves towards the selected features of its level, and the layers that are already trained stay approximately where they are.
- When all layers are trained together, the overlaps do not grow in such separate steps.

```quote
The layerwise protocol exhibits staircase-like growth: the layer currently being optimized develops new features aligned with the LoFi features for that layer, while already-trained layers remain approximately stable. The joint-training panel lacks these clean layerwise transitions, supporting the interpretation of Neural LoFi as a layerwise spectral approximation to the feature-discovery phase of GD.
```

## Method

The network is trained by gradient descent for $200$ steps on each hidden layer in turn; the figure leaves out the training of the readout that follows. The second panel shows the first $200$ steps of joint training. The score is the squared length of an orthonormal basis of the network's features, projected on the span of the features of the procedure and averaged over the basis. It uses the eight leading singular directions of the weights and the centred features on $10{,}000$ test images. The figure shows the gain of the score over its initial value, divided by the largest gain possible, averaged over eight random initializations (Figure 5 and Appendix J.2).

## Remarks

- The source reports the curves in a figure and gives no numbers in the text. It does not state the learning rate, the batch size or the initial scale of this experiment.
- The caption of the figure gives $20$, $40$, $60$ and $80$ retained directions for the four layers, and the list of settings in Appendix K.1 gives $20$. A span with more directions contains more of any other span, so the level of the score depends on this number.
- ReLU has no derivative at zero, so [[Early layerwise gradient descent moves a weight along the label-weighted mean and covariance of its layer's input]] does not cover this network. The comparison tests the picture behind the procedure, not the theorem.
- The source says that joint training still resembles the procedure in its test error (Figure 4), and that the clean order of the layers belongs to layerwise training.
