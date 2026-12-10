---
type: definition
kind: object
summary: The neural tangent kernel of a convolutional network in the limit of infinitely many channels, a tensor indexed by pairs of spatial positions whose trace is the scalar kernel.
source: "[[arora2019exact]]"
locator: "Section 4"
architectures: ["[[Convolutional networks]]"]
review: draft
---

Let $f(\theta, x)$ be the output of a [[Convolutional networks|convolutional network]] with $L$ convolutional layers, zero padding, stride one, a pointwise activation $\varphi$ and a dense readout, with parameters $\theta$, in the limit of [[infinitely many channels]]. The **convolutional neural tangent kernel** is the [[Neural tangent kernel (definition)|neural tangent kernel]] of this network at initialization. Its value on two images is the tensor $\Theta(x,x')$ whose entries are indexed by pairs of positions and which the recursion of the source defines from the covariance of the pre-activations (Section 4), and the scalar that a kernel regression uses is the trace of that tensor, the limit of the inner product of the gradients of the output,

$$\operatorname{tr}\Theta(x,x') = \lim_{C^{(1)},\dots,C^{(L)}\to\infty} \nabla_\theta f(\theta,x)^\top \nabla_\theta f(\theta,x'),$$

where the gradient is taken at the parameters at initialization and the number of channels $C^{(1)}, \dots, C^{(L)}$ of the hidden layers grows without bound.

The tensor has one entry for each pair of positions,

$$\Theta_{ij,i'j'}(x, x'), \qquad i, i' \in [P], \quad j, j' \in [Q],$$

because a convolutional layer pairs the gradient at one position of the grid with the gradient at another. The trace sums the entries at equal positions,

$$\operatorname{tr}\Theta(x,x') = \sum_{i=1}^{P} \sum_{j=1}^{Q} \Theta_{ij,ij}(x,x').$$

```quote
For this architecture, using the same reasoning as in Section D, we obtain the following convolutional neural tangent kernel formula. [...] Next, we can use a recursion to compute the CNTK: First, we define $\bm{\Theta}^{(0)}(\bm{x},\bm{x}^{\prime})=\bm{\Sigma}^{(0)}(\bm{x},\bm{x}^{\prime})$. [...] The final CNTK value is defined as $\mathrm{tr}\left(\bm{\Theta}^{(L)}(\bm{x},\bm{x}^{\prime})\right)$.
```

> [!notation]
> - $P$ — the number of rows of the image, in pixels.
> - $Q$ — the number of columns of the image, in pixels.
> - $C^{(l)}$ — the number of channels of layer $l$; $C^{(0)}$ is the number of channels of the input image.

## Remarks

- The source writes the input image as `\bm{x}` and the kernel of the depth-$L$ network as `\bm{\Theta}^{(L)}`, and calls it the CNTK. The definition above is the scalar-output case, as in the source.
- The trace is what the source calls the final CNTK value; the full tensor is kept because the kernel of two images at different positions is what the recursion computes, and the trace is taken only at the end.
- With a global average pooling layer before the readout, the source uses a variant of the recursion: the first and last layers are fixed, so it starts from $\Theta^{(0)} = 0$ and the last layer has no covariance term, and the final value is the mean over all $P^2 Q^2$ entries of the tensor rather than its trace (Section H).
- The limit is the one of [[infinitely many channels]], and the filters follow [[Gaussian filters at initialization]]. A convolutional network of a finite number of channels has a random kernel, and the empirical comparison of [[The convolutional neural tangent kernel falls a few points short of the network on CIFAR-10]] measures the accuracy of this kernel against the finite network.
