---
type: assumption
summary: In the one-step calculation on a random hierarchy model, the readout weights are independent Gaussians held fixed, the hidden weights start at one, and the width tends to infinity.
axis: [initialization, regime]
source: "[[cagnetta2023how]]"
locator: "Section III.3"
models: ["[[Random hierarchy model]]"]
review: draft
---

In the one-step calculation of [[cagnetta2023how]] on a [[Random hierarchy model (definition)|random hierarchy model]], a two-layer network with the ReLU activation $\varphi(x)=\max(0,x)$ acts on a one-hot encoding of an $s$-feature input patch. Its top-layer weights are drawn independently from a Gaussian distribution with zero mean and unit variance and held fixed during training, while its inner-layer weights start with every entry equal to one and are trained by gradient descent on the empirical cross-entropy loss. The width of the hidden layer tends to infinity in the mean-field limit, so the network output is identically zero at initialization.

```quote
In addition, the top-layer weights are initialized as i.i.d. Gaussian with zero mean and unit variance and fixed, whereas the $\bm{w}_{h}$’s are initialized with all their elements set to $1$ and trained by Gradient Descent (GD) on the empirical cross-entropy loss, [...] Finally, we consider the mean-field limit $W\to\infty$, so that, at initialization, $\mathcal{F}_{\text{NN}}^{(0)}\,{=}\,0$ identically.
```

## Remarks

- The source writes the hidden-layer width as `H` in its Eq. (11) and as `W` in the limit, and writes the hidden weights as `\bm{w}_{h}`; this note speaks of the width $m$ and of the inner-layer weights in words.
- The source represents each input patch as a one-hot vector whose dimension is the number of possible tuples of its level-$1$ features and treats the resulting input points as orthogonal; the fixed Gaussian top-layer weights have dimension equal to the number of classes.
- This is the initialization of the one-step analysis of Section III.3 only. The paper's empirical comparisons of deep convolutional and fully connected networks use the [[Maximal update parametrization of a convolutional network|maximal update parametrization]] instead.
