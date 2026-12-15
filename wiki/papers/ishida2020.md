---
type: paper
title: "Do We Need Zero Training Loss After Achieving Zero Training Error?"
authors: [Takashi Ishida, Ikko Yamane, Tomoya Sakai, Gang Niu, Masashi Sugiyama]
year: 2020
venue: "Proceedings of the 37th International Conference on Machine Learning (ICML 2020), PMLR 119:4604–4614"
arxiv: "2002.08709"
summary: Observes that overparameterized networks keep driving the training loss to zero after memorization, which the source says makes the model overconfident, and proposes flooding, which holds the loss at a chosen level.
review: draft
---

## What it shows

- **The observation that motivates the method** (abstract): an overparameterized network can memorize its training data with zero training error, and even after memorization the training loss keeps approaching zero, which the source says makes the model overconfident and degrades test performance. The source also states that whether zero training loss is necessary after zero training error has been achieved "remains an open issue".
- **Flooding** (Section 3, Eq. (6); Eq. (1) of the introduction): replace the training objective by the absolute value of its difference from a chosen flood level, plus the level itself, so that gradient descent runs while the loss is above the level and gradient ascent runs while it is below. The implementation is one line, is compatible with any stochastic optimizer and other regularizers, and the flood level is tuned by hyperparameter search.
- **Experiments** (Sections 4 and 5, Figures 1–5): on synthetic and benchmark datasets flooding improves test accuracy, produces a double descent curve of the test loss, and its optimal flood level often still allows memorization of the training data with zero error.

## Limits

The claim that the falling training loss after memorization makes the model overconfident is stated in the abstract and introduction; the paper's own experiments measure test accuracy and test loss, and the paper does not report a measurement of confidence or calibration. The theory (Theorem 1, Section 5.4) compares the mean squared error of the flooded and unflooded risk of any measurable estimator, under the condition that the flood level is no larger than the true risk and strictly so when the flooded risk falls below the level with positive probability; the paper says the optimal flood level is hard to choose without domain knowledge, mitigated by hyperparameter search.