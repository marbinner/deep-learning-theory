---
type: paper
title: "Explaining and Harnessing Adversarial Examples"
authors: [Ian J. Goodfellow, Jonathon Shlens, Christian Szegedy]
year: 2015
arxiv: "1412.6572"
summary: Argues that adversarial examples arise from the linearity of neural networks, gives the fast gradient sign method, and shows that training on such examples regularizes a maxout network on MNIST.
review: draft
---

## What it shows

- Explains adversarial examples in linear models: in high dimension many small perturbations aligned with the weight vector add up to one large change of the output, which the paper calls accidental steganography.
- Gives the fast gradient sign method: the perturbation of the input that is the sign of the gradient of the training cost, scaled by the radius, from the linearization of the cost around a point, and reports that it drives a shallow softmax to 99.9% error and a [[Maxout]] network to 89.4% error on MNIST at radius 0.25, and a convolutional maxout network to 87.15% error on CIFAR-10 at radius 0.1.
- Reports that training a maxout network on MNIST with the adversarial objective lowers the error on fast gradient sign examples from 89.4% to 17.9% and the clean test error to 0.782%, the best result reported on the permutation-invariant version of MNIST at the time.
- Explains transfer across models by the hypothesis that networks trained on the same task learn similar classification weights, and reports that adversarial examples generated for one model fool others (Section 8); separately, it reports that an MP-DBM has an error rate of 97.5% on adversarial examples and that an ensemble of twelve maxout networks has an error rate of 91.1% (Section 9).
- Reports that a shallow radial basis function network keeps low confidence when fooled by fast gradient sign examples, and that adding noise of the same magnitude as random perturbation during training does not reproduce the effect of adversarial training.

## Limits

The explanation of adversarial examples is a hypothesis with supporting measurements on MNIST and CIFAR-10, not a theorem about trained networks; the paper says that "a significant proportion" of the mistakes that generalize across models are consistent with linear behavior and that its hypothesis does not explain all of the maxout network's mistakes. The adversarial-training result is one architecture on one data set. The paper does not measure clean-accuracy costs of adversarial training on other data sets.
