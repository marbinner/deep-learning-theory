---
type: assumption
summary: "Each input coordinate carries a one-dimensional block predictive of the label, and the blocks differ in the number of linear pieces a classifier needs to read them."
axis: [data, target]
source: "[[shah2020pitfalls]]"
locator: "Section 3.1"
review: draft
---

The input is a $d$-dimensional vector and the binary label is predicted by every coordinate block. Each coordinate is a linear block, a noisy linear block, or a $k$-slab block whose alternating regions all agree with the label. The simplest feature is the block requiring the fewest pieces in a piecewise-linear classifier: linear in LMS-$k$, $5$-slab in MS-$(5,7)$ and MS-$5$, and MNIST in MNIST-CIFAR. All features in LMS-$5$ and MS-$(5,7)$ have equal predictive power. In MNIST-CIFAR the MNIST block is fully predictive, while the CIFAR block alone is almost fully predictive: GoogLeNet attains $95.4\%$ accuracy on the CIFAR binary classification task.

```quote
We now outline four $d$-dimensional datasets wherein each coordinate corresponds to one of three building blocks described above. [...] The synthetic datasets comprise features of varying simplicity; in LMS-k, ^LMS-k, and MS-(5,7), the first coordinate is the simplest feature and in MS-5, all features are equally simple.
[...]
All models exclusively latch on to the simpler MNIST block to acheive 100% accuracy and remain invariant to the CIFAR block, even though the CIFAR block alone is almost fully predictive of its label—GoogLeNet attains 95.4% accuracy on the corresponding CIFAR binary classification task.
```

## Remarks

The condition describes the family of datasets used in the theorem and experiments. In the MNIST-CIFAR dataset the two blocks are the vertical concatenation of an MNIST digit and a CIFAR-10 image; the source reports that models relying on the MNIST block attain $100\%$ accuracy, while the CIFAR block alone is almost fully predictive of the label.
