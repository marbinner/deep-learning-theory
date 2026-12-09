---
type: result
summary: Linear over-parameterization of the layers of a network leaves its function class unchanged but improves classification on CIFAR and ImageNet, beating explicit rank regularizers.
rigor: empirical
provenance: published
source: "[[huh2023low]]"
locator: "Section 4.1, Tables 1 to 3 and Figure 13"
assumes: ["[[Stochastic gradient descent (definition)]]", "[[CIFAR-10]]", "[[CIFAR-100]]"]
unreported: [initialization, objective]
shows: ["[[Low-rank bias]]"]
models: ["[[Matrix factorization]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

Over-parameterizing the linear layers of a network — writing each layer as a product of two matrices, which leaves the function it computes unchanged — induces a low-rank bias without adding expressive power, and it improves generalization on image classification. On a CNN with $4$ convolutional and $2$ fully connected layers trained on CIFAR10 and CIFAR100, linear over-parameterization by a factor of $4$ gains $+2.8$ and $+6.3$ test accuracy over the baseline and outperforms explicit regularizers: $\ell_1$ and $\ell_2$ penalties, nuclear norm, effective rank penalty and stable rank penalty. The gain shrinks with the depth of the original network on ImageNet: Table 3 reports gains of $+1.8$, $+0.9$ and $+0.4$ on AlexNet, ResNet10 and ResNet18, and the source reports that starting from ResNet34 the over-parameterized models perform worse than the original.

```quote
We further quantify the gain in performance from linear over-parameterization in Table 1. The learning rate is tuned per configuration, and we report the best test accuracy throughout the training. We try various over-parameterization configurations and find an expansion factor of $4$ to be the sweet spot, with a gain of $+6.3$ for CIFAR100 and $+2.8$ for CIFAR10. [...] Furthermore, we find that such implicit regularization outperforms models trained with several choices of explicit regularization.
```

## Method

The measurements are the source's. Linear over-parameterization rewrites each linear layer as a series of $d$ factors, $W = \prod_{i=1}^{d} W_i$ for a fully connected layer and a convolution series for a convolutional layer, at expansion factors $2$, $4$ and $8$ in Table 1 (the ImageNet runs of Table 3 use a factor of $2$, the hidden width being twice the original; Appendix C of the source); the number of effective parameters is unchanged. The CNN is trained with SGD, momentum $0.9$, random horizontal flip and random-resized crop; the learning rate is tuned per configuration and the best test accuracy is reported. Table 2 of the source compares against $\ell_1$, $\ell_2$, nuclear norm, effective rank and stable rank penalties over $3$ runs. On ImageNet the architectures of Table 3 are AlexNet, ResNet10 and ResNet18; the caption names ResNet34 as the depth from which no noticeable improvement was seen.

## Remarks

- The result is empirical and covers the architectures, datasets and expansion factors of the source. On ImageNet the source reports that starting from ResNet34 the over-parameterized models perform worse than the original: "adding too many layers can over-penalize the model".
- The source observes in training dynamics that both the original and the over-parameterized model show effective rank contracting throughout training and then increasing again, which the source calls an unexpected behavior not explained by prior theoretical works.
- The claim is about classification accuracy on these datasets; the source does not claim the low-rank bias is the mechanism, only that over-parameterization acts as an implicit regularizer that beats explicit ones.
