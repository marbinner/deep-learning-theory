---
type: result
summary: In fully connected networks on MNIST and VGG networks on CIFAR-100, biases, small initialization and depth lengthen or shorten the interpolation plateau.
rigor: empirical
provenance: published
source: "[[wang2023plateau]]"
locator: "Section 5, Figures 4–8"
assumes: ["[[MNIST]]", "[[CIFAR-100]]", "[[Cross-entropy loss]]", "[[Stochastic gradient descent (definition)]]", "[[Kaiming initialization with zero biases in the plateau experiments]]"]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
about: ["[[Monotonic linear interpolation]]"]
review: draft
---

On a depth-10 width-1024 fully connected ReLU network (FCN10) trained on [[MNIST]] and on VGG networks trained on [[CIFAR-100]] (without batch normalization), [[wang2023plateau]] manipulates the interpolation curve by changing the biases, the initialization scale and the depth:

- Networks with biases on all layers or on the last layer have a much longer error plateau along the interpolation than networks with no bias; the three bias settings have similar loss curves. Interpolating each bias homogeneously as $\alpha^h b^{(h)}_T$ at layer $h$ rather than linearly shortens the error plateau for networks with biases, but does not affect the loss plateau (Section 5, Figures 4 and 5).
- Smaller initialization scale lengthens the loss and error plateaus: rescaling every layer so the output is scaled by factors $1, 0.1, 0.01$ and $0.001$ from standard Kaiming initialization produces progressively longer plateaus (Figure 6). Deeper networks also have longer plateaus, comparing FCN4, FCN6, FCN8 and FCN10 on MNIST and VGG11, VGG13, VGG16 and VGG19 on CIFAR-100 (Figure 7).
- On balanced 2-class and 3-class MNIST with FCN10 carrying only an output bias, the class learned last has the largest output bias, matching the source's dynamics analysis; on 2-class MNIST class 1 is learned last with the larger bias, and on 3-class MNIST the last-learned class 1 has the highest bias while class 2 has the smallest (Figure 8).

```quote
Figure 4 shows that networks with all bias and last bias have a much longer error plateau than networks without bias. [...] Figure 5 shows that for networks with all bias or last bias, using homogeneous interpolation can significantly reduce the plateau in the error interpolation, but does not affect the loss interpolation. [...] According to Figure 6, smaller initialization does create longer plateau in loss and error interpolation. [...] According to Figure 7, deeper networks do have longer plateau in loss and error interpolation. [...] According to Figure 8, in the 2-class MNIST, number 1 is learned last and its bias is larger, which fits our theory.
```

> [!notation]
> - $\alpha$ — the interpolation coefficient, in $[0,1]$.
> - $T$ — the end of training.
> - $h$ — the layer index in the homogeneous interpolation formula.

## Method

The source trains a depth-10 width-1024 fully connected ReLU network on MNIST and VGG-16 without batch normalization on CIFAR-100 unless otherwise stated, with Kaiming-initialized weights, zero biases, and stochastic gradient descent with momentum; FCN runs use learning rate $0.01$, momentum $0.9$ and $100$ epochs, and VGG runs use momentum $0.9$, weight decay $10^{-4}$, learning rate $0.01$ decayed by $0.1$ at epochs 60 and 90, and $100$ epochs (Section 5 and Appendix D). Each interpolation uses $50$ evenly spaced points between initialization and the end of training, evaluated on the training set, and each setting is repeated from three random seeds with mean and deviation plotted (Section 5). The bias experiment compares all-layer bias, last-layer-only bias and no bias; the homogeneous interpolation replaces the linear bias path at layer $h$ by $\alpha^h b^{(T)}_h$; the initialization sweep scales all layers so that the network output is scaled by $1, 0.1, 0.01$ or $0.001$; the depth sweep compares FCN4 to FCN10 and VGG11 to VGG19.

## Remarks

- The source reports similar results on Fashion-MNIST and CIFAR-10 in Appendix D, and notes that plateaus also appear on CIFAR-100 with standard initialization even though the theorem's small-initialization condition is not met there (Section 6).
- The plateau is not itself a failure of monotonicity: the loss and error curves remain non-increasing along the path in these experiments, but stay near their random-guessing values for a range of $\alpha$ before descending (Section 5).
- [[A small initialization produces a plateau in the loss and error interpolation of a fully connected network]] gives the source's theorem explaining these observations for small initialization.
