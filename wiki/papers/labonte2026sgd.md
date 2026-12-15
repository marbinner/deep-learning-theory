---
type: paper
title: "SGD Provably Prioritizes a Shortcut Spurious Feature in the XOR Model"
authors: [Tyler LaBonte, Vidya Muthukumar]
year: 2026
venue: NeurIPS 2026
arxiv: "2606.30444"
summary: "First end-to-end analysis of a two-layer ReLU network trained by online minibatch SGD on XOR with a spurious correlation: the spurious feature grows fast and, when the correlation is strong, suppresses learning of the signal."
review: draft
---

## What it shows

- On the Boolean hypercube with the XOR target on two coordinates and a spurious correlation of strength $\mathrm{q}$ between the label and a third coordinate, with a two-layer ReLU network of width $p$ trained by online minibatch SGD (learning rate $\eta$, batch size $m$) on the logistic loss, under explicit scalings of $\eta$, $p$, the initialization scale $\theta$, $m$ and $\mathrm{q}$ (Assumption 3.1): after a number of iterations of the order $\log(d)\,\eta^{-1}$, up to logarithmic factors that depend on the initialization scale, with high probability the majority-group accuracy is at least $1 - d^{-C}$ and the minority-group accuracy at most $d^{-C}$ for a large enough constant $C$ (Theorem 3.2): the network predicts entirely through the spurious feature, even at the sample complexity at which XOR would be learned in isolation.
- Characterizes the dynamics in three phases: a short sign-alignment phase, a phase of exponential spurious-feature growth, and a phase in which the large majority-group margin slows the spurious growth while the spurious feature exponentially suppresses the growth of the signal feature (Section 4).
- For a constant correlation strength $\mathrm{q}$, beyond the reach of the theorem, simulates that the XOR signal can eventually be learned and that the network decomposes into disjoint signal and spurious subnetworks, with the spurious feature not forgotten (Section 5.1, Figures 2 and 3), and proves the crossing time in an idealized one-neuron reduction of the Phase II dynamics (Lemma 5.1).
- Reads the four main empirical findings of Shah et al. (2020) off its results and dynamics, and connects its phase lengths to the assumptions of Just Train Twice and Deep Feature Reweighting (Section 6).

## Limits

- The guarantee is for the extreme-correlation regime in which the strength of the spurious correlation is much smaller than the reciprocal of the log of the dimension, in which the proportion of minority-group data decays to zero (Remark 3.4); the constant-strength case has simulations and an idealized single-neuron analysis, and "a full formal analysis of the network dynamics is left open".
- The theorem is about a two-layer ReLU network on a specific Boolean data distribution with logistic loss and a specified set of scalings; it says nothing about other losses, depths or data, and the sample complexity it matches is that of XOR learned in isolation.
- The spurious feature is linear and the signal quadratic; the comparison of "easier" features is fixed by that choice, and the source itself frames the setting as enabling the study of low-complexity shortcuts.

> [!notation]
> - $\mathrm{q}$ — the strength of the spurious correlation on the Boolean hypercube: the minority group, whose third coordinate opposes the XOR of the first two, has probability $\mathrm{q}$. The source writes it `\lambda`; this wiki writes it upright because $\lambda$ is the penalty strength in this wiki's notation.
> - $C$ — a large enough constant, as in the source's Theorem 3.2: the same constant may differ from line to line.