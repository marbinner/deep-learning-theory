---
type: concept
summary: "Choosing the variance of each layer's weights so that the activations and the back-propagated gradients keep their scale from layer to layer."
home: "[[Optimization]]"
prerequisites: ["[[Backpropagation]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> An initialization scheme sets the variance of each layer's weights so that a signal passing forward, and a gradient passing backward, is multiplied by about one at every layer; without that, the product over the layers is an exponential in the depth.

**Initialization schemes** are the rules that draw the weights of a network before training starts. A layer multiplies the variance of a signal by a factor that its width and its weight variance fix, so a deep network multiplies it by a product of such factors: one factor slightly below one is harmless at two layers and costs a factor of two hundred at fifty. The schemes in use choose the factor from the widths of the layer so that it is one. The scheme for a network of rectified linear units, which [[he2015delving]] derives, is the [[Rectifier initialization]]: it takes the weight variance to be twice the inverse of the fan-in, because a rectifier zeroes half of its inputs. The scheme it compares with, [[Xavier initialization]], takes the inverse of the fan-in in the forward pass; the source says the [[Glorot initialization|original]] averages the forward and backward cases, and the original gives the resulting weight variance $2/(m_{l-1}+m_l)$ (Eqs. (12) and (16)). The argument behind both is a variance calculation at initialization: a derivation under stated assumptions, not a theorem about a trained network.

## Intuition

Each unit of a layer adds up the outputs of the layer below, each multiplied by a weight. If the weights have mean zero and variance $\sigma_w^2$ and the inputs are independent of them, the sum has variance $m_{l-1}\sigma_w^2$ times the expected square of an input, which is its variance only when the input has mean zero: the layer multiplies the expected square by $m_{l-1}\sigma_w^2$, and $L$ layers of the same width $m$ multiply it by $(m\sigma_w^2)^L$. A factor of $0.9$ per layer leaves $0.12$ of the variance after twenty layers and $0.005$ after fifty. The scheme therefore has one number to get right per layer, and the natural choice is the one that makes the factor exactly one.

There are two directions, not one. The gradient of the loss with respect to a layer's activation is multiplied on its way back by the transpose of the next layer's weight matrix, so it carries the factor $m_l\sigma_w^2$, with the fan-out in place of the fan-in. When the widths are equal the two factors coincide; when they are not, no single variance makes both one, and a scheme must choose. The source compares Xavier's forward case, and notes that the original averages the forward and backward cases; the rectifier scheme keeps the fan-in and pays for it with a factor of two.

The activation decides a third factor. Where the activation is approximately linear, its derivative is one and the factor above is the whole story; where it is not, the derivative enters the product. A rectifier is the extreme case: it sets half of its inputs to zero, which halves the expected square of its output, and the variance of the weights must double to compensate.

## The smallest model that shows it

Take a deep linear network with no activation: $L$ layers, $m_l$ units in layer $l$, $m_0 = d$ inputs and $m_L$ outputs, with $f(x) = W^{(L)} \cdots W^{(1)} x$, weights that are independent with mean zero and variance $\sigma_w^2$, and an input whose entries are independent with mean zero and variance $\operatorname{Var}(x)$. The recursion is exact here, because the derivative of the identity is one, and the variance of the output is

$$\operatorname{Var}\bigl(f(x)\bigr) = \operatorname{Var}(x) \prod_{l=1}^{L} m_{l-1} \sigma_w^2 .$$

With every layer of the same width $m$ this is $\operatorname{Var}(x) (m\sigma_w^2)^L$, and the depth appears only in the exponent.

Now put numbers in it. Draw the weights uniformly on the interval from $-1/\sqrt{m}$ to $1/\sqrt{m}$: the variance is $1/(3m)$, so the factor is $1/3$ and the output variance is $3^{-L}$ times the input's, which is $3^{-30} \approx 5 \times 10^{-15}$ at thirty layers, smaller than the input's by a factor of $10^{14}$. Draw them with variance $1/m$ and the factor is one at every layer, so the variance is the same in the first layer and the last. The same arithmetic with a rectifier gives the factor $\tfrac{1}{2} m \sigma_w^2$, which is one at $\sigma_w^2 = 2/m$. Those numbers are the two schemes of this page: $1/m$ for a linear network, $1/n_{\mathrm{in}}$ for the forward case of Xavier that the source compares, and $2/m$ for a rectifier.

## Formal statement

The derivation is a recursion over the layers for the variance of a signal, with the activation deciding one factor of the recursion. Two schemes come out of it: the one that [[he2015delving]] derives for a rectifier, and the one it compares with, whose derivation assumes that the activations are linear.

![[Xavier initialization]]

Xavier fixes the variance from the fan-in; the source says the original averages the forward and backward cases, and the original gives the resulting variance $2/(m_{l-1}+m_l)$ ([[Glorot initialization]], Eq. (12)). Its derivation assumes linear activations, which a rectifier is not, and the scheme that the source derives for a rectifier accounts for that with a factor of one half.

![[Rectifier initialization]]

The forward pass gives one condition on the weight variance, and the result states it together with the product over the layers that it keeps at one.

![[Rectifier initialization keeps the activation variance constant across layers]]

The backward pass gives a second condition, with the fan-out in place of the fan-in. [[he2015delving]] derives both and argues that either one suffices for both signals, because the ratio of the two products is a ratio of channel counts that is not small in the designs it uses.

![[The backward pass of a rectifier network keeps the gradient variance constant when the weights have variance two over the fan-out]]

Together the two results say what an initialization scheme is for: the variance of a signal is a product of per-layer factors, and a scheme picks the factors so that the product neither grows nor shrinks with the depth.

## Evidence and limits

Both derivations are variance calculations under stated assumptions, and [[he2015delving]] tests them by training networks at a depth where the choice decides whether training converges at all.

![[A 30-layer rectifier network trains from the rectifier initialization and stalls from the Xavier one]]

A second test uses a different kind of scheme. A random orthogonal initialization fixes more than the variance of a typical vector: it keeps the singular values of the product of the layers at one, so that no direction grows or shrinks with the depth. The result measures the learning time rather than the variance.

![[A random orthogonal initialization gives learning times that do not grow with depth]]

What the evidence does not establish is as important. The comparison of the two initializations is on one dataset, with one architecture family and one optimizer. At 22 layers both converge, and [[he2015delving]] reports that its scheme reduces the error earlier; on its 14-layer model it has not observed a clear superiority of one over the other on accuracy. The variance recursion is about the network at initialization: [[he2015delving]] states it for the initialized weights, whose entries it takes to be independent of the activations, and the weights of a trained network are not. The rectifier derivation replaces the linear regime with an expectation over the sign of the preactivation, which is exact only under the independence assumptions the source states. And a scheme fixes the scale of the signal: the source gives a sufficient condition for the signal not to grow or shrink exponentially, and the 30-layer model that its initialization makes trainable is worse than its 14-layer model.

## Relation to other ideas

The variance recursion of this page is the first term of a larger theory. [[Signal propagation at initialization]] takes it to infinitely wide networks, where the variance of one signal is joined by the correlation between the signals of two different inputs and followed through the layers; [[Edge of chaos]] is the boundary between ordered and chaotic propagation there, and [[Dynamical isometry]] is the stronger requirement that the whole Jacobian of the network has singular values near one, which the orthogonal initialization of the deep linear network above achieves exactly.

The same product appears in the other direction in [[Vanishing and exploding gradients]]: the gradient of the loss is multiplied by one factor per layer on its way back, and an initialization is one of the things that decide whether that product is exponential, together with the choice of activation.

The initialization is also one half of the pair of scalings that decide which infinite-width limit a network reaches. [[Parametrizations and scaling limits]] describes the choice, and [[Maximal update parametrization]] is the scaling of the initialization together with the per-layer learning rates in which every layer of a wide network learns features; in the [[NTK parameterization]] the weights have variance one over the fan-in and the limit is the [[Neural tangent kernel]], which is the [[Lazy and rich regimes|lazy regime]]. The [[PyTorch default initialization]] is a scheme of the same kind as those on this page.

[[Normalization layers]] and [[Residual connections]] are about keeping a deep network trainable by other means, and the wiki records no statement about what an initialization does in a network that has them: the derivations of this page are about a network without them.
