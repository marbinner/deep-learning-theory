---
type: paper
title: "Obfuscated Gradients Give a False Sense of Security: Circumventing Defenses to Adversarial Examples"
authors: [Anish Athalye, Nicholas Carlini, David Wagner]
year: 2018
venue: "ICML 2018"
arxiv: "1802.00420"
doi:
summary: "Names three ways a defense can obfuscate gradients, finds them in seven of the nine defenses of its ICLR 2018 case study, circumvents six completely and one partially, and writes that Madry et al.'s adversarial training does not cause them."
review: draft
---

## What it shows

- Names three types of obfuscated gradients — shattered gradients, nonexistent or incorrect gradients caused by non-differentiable operations or numerical instability; stochastic gradients, which depend on test-time randomness; and vanishing or exploding gradients in very deep computation — and gives, for each, a technique that overcomes it.
- Finds obfuscated gradients in seven of the nine non-certified white-box-secure defenses proposed at ICLR 2018, and circumvents six of them completely and one partially, in the original threat model each paper considers.
- Writes that it believes the adversarial training of [[madry2019towards]] does not cause obfuscated gradients: its optimization-based attacks succeed with some probability, without invalidating the claims of that paper, and the defense's own evaluation performs all of the tests for the characteristic behaviors the paper lists.
- Notes two limits of that adversarial training: it is difficult at ImageNet scale, and training exclusively on $\ell_\infty$ adversarial examples gives only limited robustness to other distortion metrics.

## Limits

The paper is about defenses and their evaluation, not about the inner maximization of adversarial training: it does not compare first-order attacks with each other on a fixed loss, and its measurements are robust accuracies of defenses, not values of the loss at their maxima. Its statement that adversarial training does not cause obfuscated gradients is a statement about the evaluation of one defense, not evidence about which adversary finds the higher maxima.