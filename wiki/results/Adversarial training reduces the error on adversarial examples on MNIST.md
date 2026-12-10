---
type: result
summary: On MNIST, training a maxout network on fast gradient sign examples cuts the error on such examples from 89.4% to 17.9% and the clean test error to 0.782%, while noise of the same radius leaves the adversarial error above 86%.
rigor: empirical
provenance: published
source: "[[goodfellow2015explaining]]"
locator: "Section 6"
assumes: ["[[Inputs in the unit box]]", "[[Adversarial training]]", "[[Cross-entropy loss]]"]
unreported: [target, initialization, regime]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Adversarial examples]]"]
review: draft
---

Training a maxout network on MNIST with the adversarial objective — the average of the loss on the clean example and on its fast gradient sign perturbation, with weight $0.5$ each — makes the model resistant to the perturbation it was trained against. The error rate on fast gradient sign examples falls from $89.4\%$ without adversarial training to $17.9\%$ with it, and the clean test error falls to $0.782\%$, the average of five training runs with different seeds (four at $0.77\%$ and one at $0.83\%$), the best result the source reports on the permutation-invariant version of MNIST, though statistically indistinguishable from the $0.79\%$ of fine-tuned DBMs with dropout (Section 6 of the source). The resistance is not total and not symmetric: adversarial examples transfer between the two models, examples from the untrained model fooling the adversarially trained one at $19.6\%$ and examples from the trained one fooling the untrained model at $40.9\%$, and the adversarially trained model is still highly confident when it is wrong, with an average confidence of $81.4\%$ on the examples it misclassifies.

```quote
The model also became somewhat resistant to adversarial examples. Recall that without adversarial training, this same kind of model had an error rate of 89.4% on adversarial examples based on the fast gradient sign method. With adversarial training, the error rate fell to 17.9%. Adversarial examples are transferable between the two models but with the adversarially trained model showing greater robustness.
```

## Method

The model is a maxout network of 1600 units per layer, larger than the 240-unit network of the original maxout result, trained on all 60,000 MNIST examples with dropout and the objective that averages the loss on the clean example and on its fast gradient sign perturbation with weight $0.5$ each, at the perturbation radius $0.25$; the number of epochs is chosen by early stopping on the error on adversarial validation examples. Five runs with different random seeds give four test errors of $0.77\%$ and one of $0.83\%$. The control trains the same network with noise added to each pixel: random noise of the same radius with either sign, or noise uniform on the interval of that radius; these reach $86.2\%$ and $90.4\%$ error on fast gradient sign examples.

## Remarks

- The clean test error without adversarial training is $0.94\%$ for the 240-unit network and $1.14\%$ for the larger one; the source reports no clean-accuracy cost of adversarial training at these sizes.
- The result is one architecture on one data set at one radius. [[madry2019towards]] report that at larger radii on CIFAR10, training only against fast gradient sign examples makes the network overfit to them, with poor accuracy on natural examples and no robustness against projected gradient descent.
- The source offers a hard-example-mining reading of adversarial training: the adversarial examples are the noisy inputs that strongly resist classification, while random noise of the same radius has zero expected dot product with the reference direction and in many cases results in a lower objective function value.
