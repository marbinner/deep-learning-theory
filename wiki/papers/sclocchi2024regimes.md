---
type: paper
title: "On the different regimes of stochastic gradient descent"
authors:
  - Antonio Sclocchi
  - Matthieu Wyart
year: 2024
venue: "Proceedings of the National Academy of Sciences 121.9, e2316301121"
arxiv: "2309.10688"
doi: 10.1073/pnas.2316301121
summary: "A solvable perceptron model and simulations of deep networks give a phase diagram in the plane of batch size and learning rate, with a critical batch size that grows as a power of the training set size."
review: draft
---

> [!notation]
> - $P$ — the number of training examples of the source; the wiki writes $n$ for the number of training examples.
> - $T$ — the SGD temperature of the source, the learning rate over the batch size, `$T = \eta/B$`.
> - $\chi$ — the exponent of the density of the informative coordinate near the decision boundary in the source's data model, `$\rho(x_1) \propto |x_1|^{\chi} e^{-x_1^2/2}$`.
> - $\kappa$ — the margin of the hinge loss of the source.
> - $B^{\star}$ — the critical batch size of the source, written `$B^{*}$`.
> - $\gamma$ — the exponent of that power law, written `$\gamma$` in the source.
> - $c$ — the factor by which the source multiplies the gradient noise scale when it varies the temperature, `$T \to c T$`; the source writes `$\sigma$`, which the wiki reserves for a standard deviation.

## What it shows

- A phase diagram in the plane of batch size $B$ and learning rate $\eta$ with three dynamical regimes of training a teacher-student perceptron to zero hinge loss by SGD: a noise-dominated regime in which the end of training depends on the temperature $T = \eta/B$, a first-step-dominated regime in which the alignment is fixed by the learning rate alone, and a gradient-descent regime at small temperature in which it depends on neither (Section 1, Section 2, Figure 1).
- The critical batch size separating the first two scales with the size of the training set as $B^{\star} \sim P^{\gamma}$ with $\gamma = 1/(1+\chi)$, the exponent set by the density of training points near the decision boundary (Section 2, Equation 14), which the source checks against its own simulations of the perceptron (Figure 4-(a)), and the same phenomenology is measured on a five-layer GELU network on parity MNIST, where the cross-over follows $B^{\star} \sim P^{0.2}$ (Section 3.1, Figure 4-(b)).
- Increasing the noise scale by a factor $c$ is the substitution $T \to c T$ in this setting, which turns the relation into $B^{\star} \sim c P^{\gamma}$; the source reads this as consistent with the critical batch size being inversely proportional to the signal-to-noise ratio of the loss gradients across training samples, as proposed by [[mccandlish2018empirical]] (Section 2).
- At a learning rate above one proportional to $\kappa P^{1/(1+\chi)}$ and a batch above $P^{2/(1+\chi)}$ with $\chi \ge 1$, the first step of SGD can fit the whole training set, and the test error is then smaller than in the noise-dominated regime (Section 2.1).

## Limits

- The derivation is for a perceptron on a separable two-class linear problem, trained on the hinge loss by SGD at a constant learning rate to zero training loss; the source states that its analysis does not consider momentum, adaptive learning rates or weight decay and leaves the extension to them to future work (Section 2.2).
- The small-batch description is an online stochastic differential equation, which replaces the empirical gradient and its covariance by their population averages; the source estimates the time beyond which it fails from a central limit argument confirmed empirically (Section 1.2.2 and SI Appendix 5).
- The results on deep networks are measurements of the alignment with the labels and of the cross-over batch size on two datasets, with no derivation of the exponent from the network.
- For a temperature below one proportional to $\kappa$ the margin, and not the SGD noise, decides which examples can be fitted, and the final size of the weight component orthogonal to the teacher no longer depends on $T$ (Section 1.3).