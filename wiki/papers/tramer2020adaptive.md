---
type: paper
title: "On Adaptive Attacks to Adversarial Example Defenses"
authors: [Florian Tramèr, Nicholas Carlini, Wieland Brendel, Aleksander Madry]
year: 2020
venue: "NeurIPS 2020"
arxiv: "2002.08347"
doi:
summary: "Circumvents thirteen published defenses with adaptive attacks, and argues that adaptive attacks cannot be automated: each defense needs an attack hand-designed for its weakest link."
review: draft
---

## What it shows

- Shows that thirteen defenses recently published at ICLR, ICML and NeurIPS can be circumvented despite the papers' own adaptive evaluations, and lays out the methodology of the adaptive attack for each: understand the defense, find its weakest link, and design the attack for it.
- Reports that AutoAttack, the state-of-the-art automated attack, applies to four of the thirteen defenses, and that in two of those it only partially succeeds where the authors' adaptive attacks break the defense completely; automated tools cannot be directly applied to many of the defenses, such as those that detect adversarial examples.
- Finds that the choice of loss function matters: on one defense, PGD on the cross-entropy loss and PGD on a margin loss reach $8.5$ and $32$ per cent success at a perturbation radius of 0.1 (Section 17), and the authors trace the gap to an attack implementation that omits the sign of the gradient, not to the losses.
- Argues that adaptive attacks should be as simple as possible while resolving the defense's optimization difficulties, and that no automated tool will comprehensively evaluate a defense, however sophisticated.

## Limits

The paper is about how to evaluate defenses, not about the loss landscape of the inner maximization: it does not compare first-order attacks with each other on a fixed loss, and its measurements are robust accuracies of thirteen defenses, not values of the loss at their maxima. Its examples of attacks beating PGD on another loss are attacks on a defense's own objective, not on the cross-entropy loss of an adversarially trained network.