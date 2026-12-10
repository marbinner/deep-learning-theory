---
type: assumption
summary: The number of channels of every hidden layer of a convolutional network grows without bound, with the size of the image and the number of samples held fixed.
axis: regime
source: "[[bietti2019inductive]]"
locator: "Proposition 2"
architectures: ["[[Convolutional networks]]"]
review: draft
---

The number of channels of every hidden layer of a [[Convolutional networks|convolutional network]] grows without bound, while the number of channels of the input, the number of positions of the grid and the number of samples stay fixed. The limit is taken over the channels, so the kernel of the network is the limit of the tangent kernel of the finite-channel networks, and not the kernel of a network of finite width.

```quote
The NTK for the above CNN, obtained when the number of feature maps $m_{1},\ldots,m_{n}\to\infty$ (sequentially), is given by $K(x,x^{\prime})=\langle\Phi(x),\Phi(x^{\prime})\rangle_{\ell^{2}({\mathbb{Z}}^{d})}$
```

## Remarks

- The source takes the number of feature maps to infinity one layer at a time; [[arora2019exact]] computes the kernel of the same limit for its convolutional architecture and writes the number of channels as `C^{(h)}`.
- This is the convolutional counterpart of [[Wide hidden layers]], which is about the widths of a fully connected network. A result about a kernel in this limit says nothing about a convolutional network of a finite number of channels, which is the gap measured by [[The convolutional neural tangent kernel falls a few points short of the network on CIFAR-10]].
