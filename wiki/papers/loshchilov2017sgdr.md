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
- The cosine decay reaches its minimum flatly — its derivative is zero at both ends of the cycle and largest in magnitude at its middle; the paper shows the decay for fixed cycle lengths of 50, 100 and 200 epochs (Section 3, Figure 1).
- On CIFAR-10 and CIFAR-100 with WRN-28-10 and a wider WRN-28-20, SGDR with restarts reaches lower test error than the default schedules of Zagoruyko and Komodakis, and an ensemble of the recommended solutions improves further (Section 4, Figures 2 and 3).

## Limits

The experiments are on CIFAR-10, CIFAR-100, Street View House Numbers and ImageNet with convolutional networks trained by SGD with momentum; the paper does not test the schedule on transformers or with adaptive optimizers. The cosine shape is one of several schedules the paper tries, alongside linear and exponential decay and restarts with doubling periods; the claim that cosine annealing is the best shape is empirical and tied to these architectures. The paper's own account of why the cyclic schedule helps is that warm restarts improve the anytime performance of SGD — the accuracy at any point in the run — rather than that the decay itself is what matters at the end of training.