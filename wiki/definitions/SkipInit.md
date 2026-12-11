---
type: definition
kind: object
family: initialization
summary: "An initialization for residual networks that scales each residual branch by a learnable scalar, which the source recommends to initialize to zero, so that every block computes the identity at initialization."
axis: initialization
source: "[[de2020batch]]"
locator: "Section 2.2"
distribution: gaussian
variance-scaling: fan-in
depth-scaled: yes
review: draft
---

**SkipInit** is an initialization for residual networks whose blocks have an identity skip connection: each residual branch carries a scalar multiplier, learned with the weights and initialized to a constant $\alpha$, which the source recommends to be zero, so that at initialization every block computes the identity and the signal passes through the skip connection alone. For a residual network of $D$ residual blocks, with block $l$ taking the input $x^{(l)}$ and computing the function $g^{(l)}$ on its residual branch, the block returns

$$x^{(l+1)} = x^{(l)} + \alpha^{(l)}\, g^{(l)}\bigl(x^{(l)}\bigr),$$

where $\alpha^{(l)}$ is the multiplier of block $l$. The source reports that deep residual networks train without normalization when $\alpha$ is at most $1/\sqrt{D}$. At the recommended value the block is the identity at initialization, and the initialization is then independent of the network's depth. The weight matrices of the branch keep their own initialization: He initialization, Gaussian weights with variance two over the fan-in, which the analysis of Section 2.1 assumes and the CIFAR experiments of Section 2.3 use, so SkipInit scales the output of the branch alone; the ImageNet experiments of Section 5 state no initialization.

```quote
SkipInit: Include a learnable scalar multiplier at the end of each residual branch, initialized to $\alpha$. [...] In section 2.3, we show that we can train deep residual networks, so long as $\alpha$ is initialized at a value of $(1/\sqrt{d})$ or smaller, where $d$ denotes the total number of residual blocks (see table 1). [...] In practice, we recommend setting $\alpha=0$, so that the residual block represents the identity function at initialization. This choice is also simpler to apply, since it ensures the initialization scheme is independent of network depth.
```

> [!notation]
> - $D$ — the number of residual blocks of the network, which the source writes `d`.
> - $\alpha^{(l)}$ — the multiplier on the output of the residual branch of block $l$: a scalar learned with the weights, initialized to the constant $\alpha$ of the definition above.
> - $g^{(l)}$ — the function that the residual branch of block $l$ computes.

## Remarks

- The family's `distribution` and `variance-scaling` are those of the weight matrices, which SkipInit leaves as it finds them: Gaussian weights with variance two over the fan-in, He initialization ([[He initialization]]), assumed in the analysis of Section 2.1 and used in the CIFAR experiments of Section 2.3; the ImageNet experiments of Section 5 state no initialization. What SkipInit adds is the scalar multiplier on each residual branch, initialized to a constant; in the recommended scheme that constant is zero, and the reference implementation sets `res_multiplier = tf.Variable(0.0)`. It is the multiplier, not the weights, that is zero there. `depth-scaled` is yes for the source's initialization at $\alpha = 1/\sqrt{D}$, whose scale depends on the number of residual blocks; the recommended $\alpha = 0$ is the depth-independent special case, which the source says makes the scheme independent of network depth.
- The source writes `d` for the number of residual blocks, which is $D$ here, and `alpha` for the multiplier. Its network is unnormalized: the normalization is removed when SkipInit is applied.
- SkipInit is designed for residual networks with an identity skip connection, such as ResNet-V2 and Wide-ResNet. On ResNet-V1, whose block applies a ReLU after the skip connection and the residual branch are added, the source reports that Regularized SkipInit is significantly worse than batch normalization and Fixup at all batch sizes; adding a scalar bias before that ReLU raises it above Fixup at batch sizes 256 and 1024, but leaves it below Fixup at 4096 and below batch normalization at all three batch sizes (Appendix F, Table 7).
- Regularized SkipInit adds biases to the convolutions and a single dropout layer before the softmax (Section 4). It is a variation used in the experiments, not part of the definition of SkipInit.
