---
type: definition
kind: object
summary: "The kernel of the features of the last hidden layer of a network at a random initialization: the kernel of a linear model trained on those features, and the covariance of the Gaussian process limit of the network."
source: "[[yang2019fine]]"
locator: "Section 2, Eq. (CK)"
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Let a fully connected network have depth $L$, widths $m_0 = d, m_1, \dots, m_L$ with $m_L = 1$ output, activation $\varphi$, and satisfy [[NTK parameterization]] with weight variance $\sigma_w^2$ and bias variance $\sigma_b^2$ in every layer. Its **conjugate kernel** is the kernel $K(x, x')$ defined by the recursion

$$K^{(1)}(x, x') = \frac{\sigma_w^2}{d}\, x^\top x' + \sigma_b^2,$$

and, for $l = 2, \dots, L$,

$$K^{(l)}(x, x') = \sigma_w^2 \, \mathbb{E}\Bigl[\varphi\bigl(z^{(l-1)}(x)\bigr)\,\varphi\bigl(z^{(l-1)}(x')\bigr)\Bigr] + \sigma_b^2,$$

where $z^{(l-1)}$ here is the argument of $\varphi$ at layer $l$ — the pre-activation of the layer below, to which the weight matrix of layer $l$ is applied — and not the output of layer $l-1$; the expectation is over the centred Gaussian pair $\bigl(z^{(l-1)}(x), z^{(l-1)}(x')\bigr)$ whose covariance is built from $K^{(l-1)}$ as in the [[Neural network Gaussian process (definition)|neural network Gaussian process]]. The conjugate kernel is $K^{(L)}$, the kernel of the last hidden layer: if the network parameters are drawn at random and a linear model is trained on the features $x \mapsto \varphi(z^{(L-1)}(x))$ of the last hidden layer, the conjugate kernel is the kernel of that linear model. In the limit of [[wide hidden layers]] the network's output is distributed as a Gaussian process with this kernel as its covariance, which is why the kernel is also called the neural network Gaussian process kernel.

```quote
The conjugate kernel is just the kernel associated to the embedding induced by a random initialization of the neural network. [...] The kernel $\Sigma^{L}$ corresponding the the last layer $L$ is the network’s conjugate kernel, and the associated Gaussian process limit is the reason for its alternative name Neural Network-Gaussian process kernel.
In short, if we were to train a linear model with features given by the embedding $x\mapsto h^{L-1}(x)$ when the network parameters are randomly sampled as above, then the CK is the kernel of this linear model.
```

> [!notation]
> - $z^{(l)}(x)$ — the pre-activation of layer $l$ on the input $x$; $z^{(0)}(x) = x$, and $z^{(L)}(x)$ is the output of the network.

## Remarks

- The source writes the widths as `n^l`, the input dimension as `n^0`, the activation as `\phi` and the kernel as `\Sigma^l`; this note writes $m_l$, $d$, $\varphi$ and $K^{(l)}$. The source's $\Sigma^L$ is this note's $K^{(L)}$, and the source's weight and bias scales $\sigma_w$, $\sigma_b$ are the standard deviations of the two variances $\sigma_w^2$ and $\sigma_b^2$ that this note writes.
- The same kernel is the compositional kernel of [[daniely2016toward]] for a fully connected skeleton, with two differences to state: [[daniely2016toward]] does not use the word "conjugate", and its Definition 5 carries no bias term, while [[daniely2017sgd]] puts its bias parameter $\beta$ inside the argument of the conjugate activation rather than as an additive term. The recursion above is the fully connected case of that definition with the bias variance added as an additive term, and the two agree because the pre-activations of a fully connected layer are Gaussian, with the correlation of the pair fixed by the previous layer; no source states that the two recursions agree.
- The kernel is taken in the limit in which the hidden widths tend to infinity, and the input width $d$ enters the first layer explicitly, as $\sigma_w^2\, x^\top x' / d$; the source does not say that the kernel is independent of the widths.
- [[daniely2017sgd]] uses the name, in "conjugate kernel space", "conjugate activation" and its title; [[daniely2016toward]] does not use the word "conjugate", though [[yang2019fine]] attributes the terminology to it; the same recursion as the covariance of the output of an infinitely wide network is the neural network Gaussian process kernel that [[Neural network Gaussian process (definition)]] writes, and this note writes it the same way.