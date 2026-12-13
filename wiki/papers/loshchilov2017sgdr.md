---
type: paper
title: "SGDR: Stochastic Gradient Descent with Warm Restarts"
authors: [Ilya Loshchilov, Frank Hutter]
year: 2017
venue: "International Conference on Learning Representations (ICLR) 2017"
arxiv: "1608.03983"
summary: Introduces cyclic learning-rate schedules for SGD, with the cosine-annealing decay from a maximum to a minimum learning rate within each cycle that later schedules copy.
review: draft
---

> [!notation]
> - $T_{\mathrm{cur}}$, $T_i$ — the number of epochs since the last restart and the length of the $i$-th cycle; the source writes them `T_cur` and `T_i`.

## What it shows

- Within the $i$-th run of a schedule with warm restarts, the learning rate decays by cosine annealing from $\eta_{\max}$ to $\eta_{\min}$ over the cycle (Equation 5): $\eta_t = \eta_{\min} + \frac{1}{2}(\eta_{\max} - \eta_{\min})(1 + \cos(\frac{T_{\mathrm{cur}}}{T_i}\pi))$, with $T_{\mathrm{cur}}$ the epochs since the last restart. At the start of a cycle the rate is $\eta_{\max}$, at its end $\eta_{\min}$ (Section 3).
- Restarts emulate a new warm-started run by raising the learning rate again at the end of each cycle, keeping the previous iterate as the starting point; the amount of the increase controls how much of the previously acquired information, such as momentum, is used (Section 3).
- The paper shows the cosine decay of Equation 5 for cycle lengths of 50, 100 and 200 epochs, and notes that the logarithmic axis of Figure 1 obfuscates its typical shape (Section 3, Figure 1). It does not discuss the shape of the decay beyond that: the flatness of the cosine at both ends of a cycle is a property the [[Cosine decay]] note derives from the formula, and not one the paper states.
- On CIFAR-10 and CIFAR-100 with WRN-28-10 and a wider WRN-28-20, SGDR with restarts reaches lower test error than the default schedules of Zagoruyko and Komodakis, and an ensemble of the recommended solutions improves further (Section 4, Figures 2 and 3).

## Limits

The experiments are on CIFAR-10 and CIFAR-100 with Wide Residual Networks — WRN-28-10, a wider WRN-28-20 and, in the supplementary material, WRN-28-1 — on a dataset of EEG recordings, whose reference pipeline is the convolutional network of Schirrmeister et al. (2017), and on a downsampled ImageNet with WRN-28-10, all trained by SGD with momentum; SVHN is named only as a dataset on which Zagoruyko and Komodakis had obtained state-of-the-art results, and is left to future work (Section 6). The paper does not test the schedule on transformers or with adaptive optimizers. The paper tries one decay shape, cosine annealing (Equation 5), with cycle lengths fixed and doubled (`T_mult` = 1 and 2) and two initial learning rates; it makes no claim that cosine is the best shape. The paper states that the main purpose of the warm restart scheme is to improve the anytime performance of SGD, and that it does not claim any effect related to multi-modality.