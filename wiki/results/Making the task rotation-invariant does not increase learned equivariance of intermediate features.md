---
type: result
summary: A seven-layer convolutional network trained on rotated versions of a digit set learns the same amount of rotation equivariance in its intermediate features whether the task asks for a rotation-invariant or a rotation-equivariant answer.
rigor: empirical
provenance: published
source: "[[bruintjes2023affects]]"
locator: "Section 4.3, Figure 5"
assumes: ["[[MNIST]]"]
models: []
architectures: ["[[Convolutional networks]]"]
unreported: [initialization, objective, algorithm, regime]
quantity: ["[[Learned equivariance of a feature map]]"]
about: ["[[Learned equivariance]]"]
review: draft
---

Train the source's seven-layer convolutional network — seven layers of $3 \times 3$ convolutions with $20$ channels each, rectified linear activations, batch normalization and max-pooling after the second layer — on a set of digits, and measure the [[Learned equivariance of a feature map|learned rotation equivariance]] of the trained network over $2{,}000$ validation images, averaged over the rotations by $90$, $180$ and $270$ degrees, each experiment repeated with three random seeds. Make the task rotation-invariant — every image randomly rotated among the four multiples of $90$ degrees, and the label always the digit — or rotation-equivariant — the same images, with the label recording the rotation too — or leave it neither way. Up to the late part of the network, after the global average pooling layer, the learned equivariance does not differ significantly among the three tasks: rotation-equivariance in the task does not make the intermediate features more equivariant.

```quote
Secondly, we do not see any significant differences between MNIST6, MNIST6-Rot-Inv and MNIST6-Rot-Eq, up to a later stage, which may indicate that early convolutional layers learn features with some amount of rotation equivariance regardless of the rotation invariance of the task. [...] We conclude that introducing equivariance into the task does not significantly affect the learned equivariance of intermediate features.
```

## Method

Section 4.3 of [[bruintjes2023affects]] and its Figure 5. The three data sets are MNIST6, MNIST without the classes $0$, $1$, $6$ and $8$, which are close to their own $180$-degree rotations; MNIST6-Rot-Inv, where every digit is randomly rotated by one of $\{0^{\circ},90^{\circ},180^{\circ},270^{\circ}\}$ upfront and every rotation carries the same label, so the task is invariant; and MNIST6-Rot-Eq, built the same way but with every combination of digit and rotation a class of its own, so the task is equivariant. The score is the layer's [[Learned equivariance of a feature map]] under those rotations, computed over $2{,}000$ validation images; each experiment is repeated three times with different random seeds. The network is trained for $100$ epochs with Adam, batch size $128$, learning rate $0.01$, $L2$ regularization $0.0005$, and weight decay by a factor of $10$ at epochs $25$ and $50$.

## Remarks

- The null result is about the intermediate features before the global average pooling layer. In the late part, after pooling, the tasks that impose invariance or equivariance do show an increase, which the source reads as evidence that global average pooling plays a significant role in achieving equivariance.
- The source reports no significant difference between the invariant and the equivariant task: the rotation in the task does not decide whether equivariance or invariance the network learns.
- The source also reports that the rotation equivariance is much larger than the rotation invariance in the early and middle layers: the network learns rotated versions of the same feature in different channels rather than invariant features in single channels.
- The data sets are MNIST6 and its two rotations, which the source constructs itself and for which this wiki has no definition note; the note is left out of `assumes` rather than pointed at a page that does not exist. The source does not report the initialization of the weights or the loss beyond Adam and $L2$ regularization, so `unreported` names those parts of the setup.
- A related finding in the same paper is that the relationship between the learned translation equivariance of the intermediate features and the ImageNet validation accuracy is weak over the six tested models (Section 4.2).