---
type: result
summary: For every model of every one of three networks studied on MNIST, a pixel-level perturbation small enough to leave the image visually unchanged flips the prediction, with an average minimum distortion between 0.058 and 0.14.
rigor: empirical
provenance: published
source: "[[szegedy2014intriguing]]"
locator: "Section 4.2, Table 1"
assumes: ["[[Inputs in the unit box]]", "[[Cross-entropy loss]]"]
unreported: [target, initialization, algorithm, regime]
architectures: ["[[Multilayer perceptron]]"]
shows: ["[[Adversarial examples]]"]
about: ["[[Adversarial examples]]"]
review: draft
---

On MNIST, for each of six classifiers — three softmax classifiers trained with weight decays from $10^{-4}$ to $1$, two sigmoid networks of 100-100-10 and 200-200-10 units, and an autoencoder with a softmax readout — the box-constrained L-BFGS of [[Adversarial perturbation]] found, for every image they tried, a perturbation that flips the prediction and leaves the image visually unchanged: the average minimum distortion needed to reach $0\%$ accuracy on the training set is between $0.058$ and $0.14$ on the $[0,1]$ pixel scale (Table 1 of the source), the smallest for the 100-100-10 sigmoid network and the largest for the heavily regularized softmax with weight decay $1$. A control with Gaussian noise of standard deviation $0.1$, comparable in size, leaves the images classified correctly in about half the cases, while the adversarial examples are never classified correctly.

```quote
For all the networks we studied (MNIST, QuocNet [10], AlexNet [9]), for each sample, we have always managed to generate very close, visually hard to distinguish, adversarial examples that are misclassified by the original network
```

## Method

The six models are the ones Table 1 of the source lists: linear (softmax) classifiers FC10 at three weight decays, two sigmoid networks, and an autoencoder with a softmax readout, all trained with L-BFGS until convergence. The perturbation is the approximate minimum-distortion image of [[Adversarial perturbation]]: box-constrained L-BFGS on the penalty that weighs the size of the displacement against the loss at the target label, with a line search on the weight. The distortion is the $\ell_2$ norm of the perturbation, averaged over the test examples; the random-distortion control draws Gaussian noise of the stated standard deviation.

## Remarks

- The same construction works on a convolutional car classifier trained on top of the features of a pretrained network ("QuocNet") and on AlexNet on ImageNet, with an average distortion of $0.006508$ on a $0$–$255$ pixel scale over 64 examples (Figure 5 of the source); the source says it has no convolutional MNIST results yet.
- The finding is one perturbation set and one target label per image: the source constructs the closest image of another class, not the smallest perturbation of any kind. The paper itself calls the exact computation of the minimum-distortion image hard and reports an approximation.
- The source reports no confidence intervals and no distribution of the distortion across examples, only its average; the target, the initialization and the training algorithm beyond "L-BFGS until convergence" are what the experiment section says, and nothing more.
