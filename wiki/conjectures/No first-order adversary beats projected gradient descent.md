---
type: conjecture
status: open
summary: No first-order adversary finds significantly better local maxima of the adversarial loss than projected gradient descent, so training against it defends against all current first-order attacks.
provenance: published
source: "[[madry2019towards]]"
locator: "Section 3.2"
assumes: ["[[Inputs in the unit box]]", "[[Projected gradient descent adversary]]", "[[Cross-entropy loss]]"]
architectures: ["[[Convolutional networks]]"]
about: ["[[Adversarial examples]]"]
review: draft
---

As long as an adversary uses only gradients of the loss with respect to the input, it will not find significantly better local maxima of the adversarial loss inside the perturbation ball than [[Projected gradient descent adversary|projected gradient descent]] does. If a model is trained to be robust against the projected gradient descent adversary, it is therefore robust against a wide range of attacks that encompasses all current first-order approaches.

```quote
As long as the adversary only uses gradients of the loss function with respect to the input, we conjecture that it will not find significantly better local maxima than PGD.
```

## Evidence

The conjecture rests on the measurements of [[Local maxima of the inner adversarial problem are concentrated]]: over $10^5$ random restarts per example on MNIST and CIFAR10, the local maxima found by projected gradient descent have well-concentrated losses without outliers, and no restart found a significantly better one. The supporting experiment is in Section 5 of the source: networks trained against the adversary resist a wide range of other attacks, white-box and black-box, including those with the Carlini–Wagner loss and transfer attacks from other networks.

## Remarks

- The source states the conjecture for first-order adversaries only: adversaries that query the model without gradients, or that exploit structure the gradient does not show, are outside it.
- The exploration does not preclude isolated maxima with much larger loss; the source says such maxima are hard to find with first-order methods, which is what the conjecture claims and not that they do not exist.
- The source compares the attack model to the polynomially bounded adversary of modern cryptography and says that a thorough understanding of the computational complexity of many recent machine learning problems has not been developed; it adds that first-order attacks are, in some sense, universal for the current practice of deep learning.
