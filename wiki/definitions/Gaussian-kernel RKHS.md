---
type: definition
kind: object
summary: The reproducing kernel Hilbert space of the Gaussian kernel, the function space that random Fourier features approximate as their number grows.
axis: architecture
source: "[[belkin2019reconciling]]"
locator: "Section 2"
models: ["[[Kernel ridge regression]]"]
review: draft
---

The **Gaussian-kernel RKHS** is the reproducing kernel Hilbert space $\mathcal{H}$ of the Gaussian kernel $K(x, x') = \exp\left(-\lVert x - x' \rVert^2 / 2\right)$: the completion of the span of the functions $K(x, \cdot)$ under the inner product that has $\langle K(x, \cdot), K(x', \cdot) \rangle = K(x, x')$. It is the limit of the random Fourier feature class as the number of features grows.

```quote
Note that ${\mathcal{H}_{N}}$ is a randomized function class, but as $N\to\infty$, the function class becomes a closer and closer approximation to the Reproducing Kernel Hilbert Space (RKHS) corresponding to the Gaussian kernel, denoted by ${\mathcal{H_{\infty}}}$.
```

## Remarks

The source writes `\mathcal{H_{\infty}}` for this space and `N` for the number of random features. Its Section 2 draws the frequencies from the standard normal distribution, which gives the Gaussian kernel of bandwidth $1$ defined here. Appendix C.1 states the distribution as `\mathcal{N}(0,\sigma^{-2}I)` and sets its bandwidth parameter `\sigma` to 5 for MNIST, SVHN and CIFAR-10, 0.1 for 20-Newsgroups and 16 for TIMIT, so the kernel of those experiments is not the one defined here. The space is the limit of the class of finite sums of complex exponentials whose frequencies are drawn from a normal distribution, which is the [[Random features model (definition)|random features model]] with the complex exponential as its feature map.
