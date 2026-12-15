---
type: assumption
summary: The generator is a convolutional network that maps a fixed input tensor to an image and is not trained on a dataset beforehand.
axis: architecture
source: "[[ulyanov2020deep]]"
locator: "Section 2"
review: draft
---

An **untrained convolutional generator** is a convolutional network that maps a fixed input tensor to an image, with layers that alternate filtering operations such as convolution, upsampling and nonlinear activation, and whose parameters are not learned from a dataset before it is fitted to the image of interest.

```quote
A deep generator network is a parametric function $x=f_{\theta}(z)$ that maps a code vector $z$ to an image $x$.
[...]
We do so by interpreting the neural network as a parametrization $x=f_{\theta}(z)$ of the image $x\in\mathbb{R}^{3\times H\times W}$.
In this view, the code is a fixed random tensor $z\in\mathbb{R}^{C^{\prime}\times H^{\prime}\times W^{\prime}}$ and the network maps the parameters $\theta$, comprising the weights and bias of the filters in the network, to the image $x$.
The network itself has a standard structure and alternates filtering operations such as linear convolution, upsampling and non-linear activation functions.
[...]
Since no aspect of the network $f_{\theta}$ is learned from data beforehand, such deep image prior is effectively handcrafted, just like the TV norm.
```

## Remarks

- This is the general architecture condition of the experiments; the [[Hourglass convolutional generator (definition)]] is the specific architecture used for most of them, while the U-Net and ResNet of the architecture comparisons are other untrained convolutional generators.
- The source states that no aspect of the network is learned from data beforehand (Section 1 and Section 2).
