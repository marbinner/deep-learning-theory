---
type: result
summary: On MNIST and CIFAR-10, the fast gradient sign method at a small perturbation radius drives a softmax classifier, a maxout network and a convolutional maxout network to error rates of 99.9%, 89.4% and 87.15%.
rigor: empirical
provenance: published
source: "[[goodfellow2015explaining]]"
locator: "Section 4"
assumes: ["[[Inputs in the unit box]]", "[[Fast gradient sign method]]", "[[Cross-entropy loss]]"]
unreported: [target, initialization, regime]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
about: ["[[Adversarial examples]]"]
review: draft
---

Applying the [[Fast gradient sign method]] to trained classifiers misclassifies their inputs at a small radius. On the MNIST test set with pixel values in $[0,1]$ and a perturbation radius of $0.25$, a shallow softmax classifier has an error rate of $99.9\%$ with an average confidence of $79.3\%$ on the wrong class, and a maxout network misclassifies $89.4\%$ of the adversarial examples with an average confidence of $97.6\%$ ([[goodfellow2015explaining]], Section 4). On a preprocessed version of the CIFAR-10 test set with a convolutional maxout network, a radius of $0.1$ gives an error rate of $87.15\%$ and an average probability of $96.6\%$ on the incorrect labels. The source reads the success of the cheap one-step method as evidence for its interpretation: adversarial examples are a result of linearity, not of extreme nonlinearity.

```quote
We find that this method reliably causes a wide variety of models to misclassify their input. See Fig. 1 for a demonstration on ImageNet. We find that using ${\epsilon}=.25$, we cause a shallow softmax classifier to have an error rate of 99.9% with an average confidence of 79.3% on the MNIST (LeCun+98) test [...] In the same setting, a maxout network misclassifies 89.4% of our adversarial examples with an average confidence of 97.6%. Similarly, using ${\epsilon}=.1$, we obtain an error rate of 87.15% and an average probability of 96.6% assigned to the incorrect labels when using a convolutional maxout network on a preprocessed version of the CIFAR-10 (Krizhevsky & Hinton, 2009) test
```

## Method

The perturbation is the one of [[Fast gradient sign method]]: the sign of the gradient of the training cost with respect to the input, scaled by the radius, with one backpropagation per example. MNIST pixels are rescaled to $[0,1]$; the CIFAR-10 preprocessing is the one of the maxout paper, with a standard deviation of roughly $0.5$. The error rate is the fraction of adversarial examples the model misclassifies, and the confidence is the average probability the model assigns to the incorrect label.

## Remarks

- The MNIST number for the shallow softmax is at a radius of $0.25$, half the pixel range; the source argues that a classifier should handle perturbations of that width because human observers read such images without difficulty.
- The method gives no guarantee: it is a linearization, and [[madry2019towards]] show that stronger iterative attacks find adversarial examples that FGSM misses, and that training only against FGSM leaves a model without robustness against projected gradient descent at large radii.
- [[kurakin2017adversarial]] extend the same method to the physical world: printed and photographed adversarial images still fool Inception v3 on ImageNet.
