---
type: foundation
summary: "Networks whose output scales as a power of the weights, as with ReLU units and no biases."
home: "[[Foundations]]"
prerequisites: []
review: draft
---

A network is **homogeneous** when its output scales as a power of a positive factor applied to all its parameters. A ReLU network with no biases is homogeneous of order equal to its depth; a network with a bias term in every layer is not, since its output no longer scales as a power of the factor. The rest of the wiki uses homogeneity as a hypothesis on the network architecture: [[Implicit bias of homogeneous networks]] shows that training a homogeneous network with a logistic-type loss drives the parameters to infinite norm, with every limit point of the normalized parameters along a point that satisfies the KKT conditions of a margin-maximization problem — not necessarily its maximum-margin point — and [[Lazy and rich regimes]] shows that the scale of the initialization decides between kernel and rich behaviour for homogeneous models.

## Definition

The formal definition is [[Homogeneous network]]: a network is **positively homogeneous** of order $L$ if scaling all its parameters by a positive factor scales its output by a power of that factor for every input. A fully connected or convolutional network with ReLU or LeakyReLU activations and no bias terms is homogeneous, with $L$ equal to the number of layers; the source's examples of homogeneous networks are the ones with the bias terms removed. A network with a bias term in every layer is not homogeneous: scaling the weights scales the activation of each layer but leaves its bias unchanged, so the output does not scale as a single power of the factor.

The condition restricts the network output only: the data, the loss and the optimizer enter as their own assumptions, not as part of homogeneity. The assumption [[Near-homogeneous network]] extends it to networks whose output grows like a polynomial around a leading homogeneous term, covering residual connections and some non-homogeneous activations; the assumption [[Strong separability condition]] is the data condition under which the margin results hold for such networks.

## Facts used in this wiki

**The margin results.** Training a homogeneous network with an exponential or logistic-type loss under the conditions in [[Homogeneous network training conditions]] drives the parameters to infinite norm, and every limit point of the normalized parameters is along a point that satisfies the KKT conditions of the [[Maximum-margin problem for homogeneous networks]] — a stationary point, not necessarily the maximum-margin one. For [[Gradient flow (definition)|gradient flow]], the [[Smoothed normalized margin]] increases and every limit point of the normalized parameters is along such a point; for [[Gradient descent (definition)|gradient descent]] with a twice continuously differentiable network output, the same holds along a subsequence. The statement is in [[Implicit bias of homogeneous networks]], which embeds the theorems of [[lyu2020gradient]].

**The rates.** The training loss and the parameter norm follow tight rates set by the order of homogeneity $L$: the loss falls and the norm grows at rates that depend on $L$, as the statement [[The training loss and the parameter norm of a homogeneous network follow tight rates]] says, also from [[lyu2020gradient]].

**The kernel-regime scaling.** For a homogeneous model initialized at a large scale, the scale of the initialization decides whether training follows the [[Neural tangent kernel (definition)|neural tangent kernel]] at initialization or enters a rich regime with a different implicit bias. On the [[Diagonal linear network (definition)|diagonal linear network]], the gradient flow interpolant has the smallest $\ell_2$ norm at a large initialization scale and the smallest $\ell_1$ norm at a small one. The statements are [[The scale of the initialization sets the implicit bias of a diagonal linear network]] and [[Gradient descent on a two-layer linear model interpolates with the smallest L2 norm at a large scale and with the smallest L1 norm at a small one]], from [[woodworth2020kernel]]; the regime as a whole is [[Lazy and rich regimes]].

**Beyond homogeneous networks.** The extension to [[Near-homogeneous network]] covers residual connections and some non-homogeneous activations: under the [[Strong separability condition]], [[Gradient flow (definition)|gradient flow]] increases a modified margin and the iterates converge in direction, with a limit that satisfies the KKT conditions of a margin-maximization problem for the homogenized network. The statement is [[Gradient flow on a near-homogeneous network converges to a KKT point of a margin maximization problem]], from [[cai2025implicit]]. The open problem [[Implicit bias beyond homogeneous models]] collects what is not yet known where even this extension does not reach: normalization layers and softmax attention, which [[cai2025implicit]] state violate near-homogeneity.

## Where it is used

- [[Implicit bias of homogeneous networks]] is the main consequence: training a homogeneous network drives its parameters to infinite norm, with every limit point of the normalized parameters along a point that satisfies the KKT conditions of the margin-maximization problem, not necessarily its maximizer.
- [[Implicit bias of gradient descent]] is the linear case $L = 1$, where the selected direction is the maximum-margin classifier of the [[Maximum-margin classifier]].
- [[Max-margin bias on separable data]] is the linear case for gradient descent with a loss that has an exponential tail.
- [[Activation functions]] assumes that ReLU and LeakyReLU activations scale with their argument, which is what makes a bias-free ReLU network homogeneous.
- [[Lazy and rich regimes]] uses homogeneity to show that the scale of the initialization decides between kernel and rich behaviour for homogeneous models, the large-scale end being the kernel regime and the small-scale end the rich one; the width plays its own role only in the asymmetric matrix factorization models.
- [[Limitations of the kernel regime]] is the collection of results that measure what a network gains by moving its features; the rich regime is the one [[woodworth2020kernel]] names the "feature-learning" regime, because the tangent kernel changes during training, and which homogeneous models enter at small initialization scale.
- [[Implicit bias beyond homogeneous models]] is the open problem: what does gradient descent select in networks with normalization layers and softmax attention, which [[cai2025implicit]] state violate near-homogeneity?
