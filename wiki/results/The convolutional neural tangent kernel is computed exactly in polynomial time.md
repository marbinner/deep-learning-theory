---
type: result
kind: proposition
summary: The final kernel value of the globally average-pooled convolutional neural tangent kernel on n images is computed exactly by a recursion over the layers in time quadratic in the number of images and the number of pixels.
rigor: proved
provenance: published
source: "[[arora2019exact]]"
locator: "Section 4; Appendix I"
assumes: ["[[Gaussian filters at initialization]]", "[[Infinitely many channels]]"]
uses: ["[[Convolutional neural tangent kernel]]"]
independent-of: [data, target, objective, algorithm]
architectures: ["[[Convolutional networks]]"]
review: draft
---

Let a convolutional network have $L$ convolutional layers with zero padding, stride one and the rectified linear unit, followed by a global average pooling layer and one fully connected layer, in the limit of [[infinitely many channels]] with [[Gaussian filters at initialization]]. Let $\Theta$ be its [[Convolutional neural tangent kernel|convolutional neural tangent kernel]]. On $n$ images of $P \times Q$ pixels, the $n \times n$ matrix of the final kernel values of this architecture — the mean over all $P^2Q^2$ entries of $\Theta^{(L)}$, with $\Theta^{(0)} = 0$ and no covariance term in the last layer — is computed exactly, with no sampling, by a recursion over the layers whose cost is

$$O\bigl(n^2 P^2 Q^2 L\bigr)$$

operations. Each step of the recursion stores one $PQ \times PQ$ matrix per pair of images, multiplies it by the covariance of the activation derivatives, adds the covariance of the activations for every layer before the last, and sums the result over the window of each position.

```quote
To compute the CNTK matrix corresponding to a CNN with GAP that has $L$ convolution layers and one fully-connected layer on $n$ samples, the time complexity is $O(n^{2}{P}^{2}{Q}^{2}L)$. Previous work assumed that directly computing convolutional kernel (with pooling) exactly is computationally infeasible, and thus resorted to approximations like Monte Carlo sampling (Novak et al., 2019).
```

## Proof

In the source. The recursion is the CNTK formula of Section 4, with the changes of Section H for global average pooling: the covariance of the pre-activations at two positions is the sum over the window of the covariance of the activations, and the tangent kernel of a layer is the sum over the window of the entrywise product of the covariance of the activation derivatives with the tangent kernel of the layer below, plus the covariance of the activations, except in the last layer, where the covariance term is absent because the readout is fixed. The algorithm of Appendix I evaluates the two Gaussian expectations of Eqs. (11) and (12) in closed form for the rectified linear unit, using Eqs. (37) and (38) when the variances of the two pre-activations are one and Eqs. (39) and (40) otherwise, so that no numerical integration is needed. The cost is that of the $L$ layers, each of which multiplies matrices of size $PQ \times PQ$ for each of the $n^2$ pairs of images, which gives the bound.

## Remarks

- The bound counts the cost of the kernel matrix alone, not the cost of the kernel regression that is fitted with it. The source reports that it scales the exact computation to the full CIFAR-10 training set and a 20-layer network with global average pooling, where earlier work had resorted to Monte Carlo approximations of the kernel (Section 4).
- The source gives the cost for the architecture with global average pooling, which is the one it uses in its experiments; for the vanilla architecture the final value is the trace of the tensor instead of the mean over its entries (Section 4).
- The closed forms of Appendix I are for the rectified linear unit; the recursion itself is stated for any activation whose Gaussian expectations can be evaluated.
- The kernel is the one of the limit of [[infinitely many channels]]; the statement is about computing it, not about training a network of finitely many channels.
