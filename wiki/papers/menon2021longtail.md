---
type: paper
title: "Long-tail learning via logit adjustment"
authors: [Aditya Krishna Menon, Sadeep Jayasumana, Ankit Singh Rawat, Himanshu Jain, Andreas Veit, Sanjiv Kumar]
year: 2021
venue: "ICLR 2021"
arxiv: "2007.07314"
summary: Post-hoc logit adjustment subtracts the log class frequency from the scores of a trained classifier, and the logit adjusted loss puts that offset into the training loss; both are consistent for the balanced error.
review: draft
---

## What it shows

> [!notation]
> - $\tau$ — the scaling parameter of the post-hoc adjustments: the exponent of the class frequency that the scores are divided by, and of the log class frequency that the logits are offset by; the source writes it `$\tau$`, and $\tau=1$ the untuned value and $\tau^{\star}$ its best-tuned value.
> - $\alpha_y$ — the weight the pairwise margin loss gives to the example of label $y$; the source writes it `$\alpha_{y}$`.
> - $\Delta_{yy'}$ — the desired gap between the scores of classes $y'$ and $y$ that the loss demands of a minimizer; the source writes it `$\Delta_{yy^{\prime}}$`.
> - $\delta$ — a vector of positive constants that parametrizes the consistent family of weights and margins; the source writes it `$\delta$`.
> - $\mathrm{f}_y$ — the frequency of class $y$; the source writes it `$\pi_{y}$`, a letter this wiki gives to the ratio of the circumference of a circle to its diameter.
> - $\nu_y$ — the quantity the weight-normalisation baselines divide the score of class $y$ by: the weight norm $\lVert w_y \rVert$ of its classifier row, or its class frequency; the source writes it `$\nu_{y}$`.

- The Bayes-optimal predictor for the balanced error maximizes the class-conditional probability $\mathbb{P}(x\mid y)$ (Section 3, Equation 7), and for fixed class-conditionals varying the class priors does not change the optimal scorers; the optimal scorer is obtained by subtracting the log class priors from the logits of the native posterior (Section 3, Equation 8).
- Theorem 1: the pairwise margin loss with weights $\alpha_y = \delta_y / \mathrm{f}_y$ and margins $\Delta_{yy'} = \log(\delta_{y'}/\delta_y)$, for any fixed positive vector $\delta$, is Fisher consistent for the balanced error; the choice $\delta_y = \mathrm{f}_y$ gives the logit adjusted loss of Equation 10 and the choice $\delta_y = 1$ gives the classic balanced loss.
- Weight normalisation is not consistent for the balanced error, because it is a multiplicative correction to the logits (Section 4.2); separately, its usual choice $\nu_y = \lVert w_y \rVert_2$ is ineffective under Adam, whose weight norms are anti-correlated or independent of frequency (Section 2, Figure 1).
- On a synthetic binary task with a 5% minority class, the logit adjusted loss tracks the Bayes-optimal balanced error while the adaptive-margin and equalised-margin losses do not (Section 6.1).
- On long-tailed CIFAR-10, CIFAR-100, ImageNet-LT and iNaturalist with ResNet backbones, at $\tau=1$ the logit adjusted loss and post-hoc logit adjustment lower the test balanced error below plain training and below the untuned weight normalisation on all four datasets (Section 6.2, Tables 3 and 4); the tuned weight normalisation ($\tau^{\star}$) is below the logit adjusted loss on CIFAR-10-LT in Table 3 (21.50 against 22.33), and in the iNaturalist / ResNet-152 columns of Table 4 the adaptive margin loss (31.18 at 90 epochs, 29.46 at 200) and the tuned post-hoc logit adjustment (31.08 at 90 epochs, 29.74 at 200) are below the logit adjusted loss (31.15, 30.12).

## Limits

- The consistency theorems are about the minimizer of the expected loss over all measurable scorers, not about what an optimizer finds in a network in finite time; the source notes the binary necessary and sufficient condition only in Appendix B.1.
- The experiments are on four image-classification datasets with ResNet backbones trained with stochastic gradient descent with momentum; in Table 3 the adaptive-margin row mixes the source's runs with numbers quoted from Cao et al. (2019) and the weight-normalisation rows quote Kang et al. (2020).
- The combination of the logit adjusted loss with the adaptive margin of Cao et al. (2019) is heuristic and unanalysed.
