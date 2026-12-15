---
type: result
summary: "For the blocks of a pre-trained ResNet20 on CIFAR-10 and of Inception-V3 on ImageNet, the loss rises further along a block's top Hessian eigenvector the larger that eigenvalue is, in either direction from the trained parameters."
rigor: empirical
provenance: published
source: "[[dong2019hawq]]"
locator: "Section III-A, Figures 1 to 3"
about: ["[[Quantization of neural networks]]"]
assumes: ["[[CIFAR-10]]", "[[ImageNet]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization, objective, algorithm, regime]
review: draft
---

Let a classifier trained in floating point be partitioned into blocks, and for each block $i$ let $c_i$ be the largest eigenvalue of the Hessian of the loss with respect to the weights of that block, computed at the trained parameters, and $v_i$ a top eigenvector of the same Hessian. Perturb the weights of one block by $a v_i$ and leave the other blocks as they are, and let the loss of the classifier follow as $a$ grows away from zero, in either direction from it. Then on ResNet20 with [[CIFAR-10]] and on Inception-V3 with [[ImageNet]] the blocks differ by orders of magnitude in $c_i$ — the source says ResNet20 is an order of magnitude more sensitive to perturbations of its ninth block than of its last — and the one-dimensional loss along $a v_i$ rises further and faster for the blocks with the larger $c_i$ than for the flatter ones.

```quote
The distribution of these eigenvalues for different blocks are shown in Figure 1 for ResNet20 on Cifar-10 and Inception-V3 on ImageNet. As one can see, different blocks exhibit orders of magnitude difference in the Hessian spectrum. For instance, ResNet20 is an order of magnitude more sensitive to perturbations to its $9^{th}$ block, than its last block. [...] It can be clearly seen that blocks with larger Hessian eigenvalue (i.e., sharper curvature) exhibit larger fluctuations in the loss, as compared to those with smaller Hessian eigenvalue (i.e., flatter curvature).
```

> [!notation]
> - $c_i$ — the largest eigenvalue of the Hessian of the loss with respect to the weights of block $i$, at the parameters that training returned: the block's own [[Sharpness (definition)|sharpness]].
> - $v_i$ — a top eigenvector of that Hessian, the direction along which the loss of block $i$ curves most steeply.
> - $a$ — the scale of the perturbation of one block along its top eigenvector: the weights of that block move by $a v_i$ and the others stay. It takes both signs, as the source's scalar `\epsilon` does, and $a = 0$ is the trained parameters with no perturbation.

## Method

The eigenvalues are the top eigenvalues of the block Hessians, computed matrix-free by the power iteration of Algorithm 1 of the source at the parameters that training returned, for the eleven blocks of ResNet20 on CIFAR-10 and for the seventeen blocks of Inception-V3 on ImageNet. Figure 1 of the source plots that top eigenvalue for every block of the two networks and says nothing else; the one-dimensional plots are the loss of the classifier against the scalar $a$ that scales a perturbation of one block along its top eigenvector, with the other blocks fixed, and they are Figures 2 and 3 of the source. The three-dimensional plots perturb one block along its two top eigenvectors at once, and they are in Figures 6 and 7 of the source, in its Appendix VII-B, for the ninth and last blocks of ResNet20 and the second and last of Inception-V3; the caption of Figure 1 sends the reader there for the landscapes of the other blocks.

## Remarks

- The perturbation here is not quantization: the weights are moved along one direction of the block's Hessian by a scalar of either sign, and the network is the floating-point one. The statement is about the curvature of the loss around the trained parameters, which the source reads as the reason a block with a large eigenvalue needs more bits, and it does not measure the loss of a quantized network. The source writes the scalar as `\epsilon` and the eigenvalue as `\lambda_i`; here they are $a$ and $c_i$, because $\lambda$ is the strength of a penalty in this wiki's notation. The loss of Eq. (1) of the source is the mean over its training set of the loss of each example, and Section III-A does not say on which set the loss of its figures is evaluated, so the statement says "the loss" and names no set beyond the two of the networks.
- The claim about the sensitivity of the blocks is the source's reading of its own figures: it reports that the eigenvalues of the blocks differ by orders of magnitude and that the loss fluctuates more along the eigenvectors of the larger ones, on two architectures and one dataset each, and it gives no fit or a correlation coefficient.
- The eigenvalues are those of the Hessian of each block on its own, taken with the other blocks at the trained values; the source does not compare them with the eigenvalues of the Hessian of the whole network, and its method works with the block-diagonal approximation $H_i \approx \lambda_i I$.