---
type: result
summary: With a CIFAR-10 ResNet-20 and gradient-guided Monte Carlo, likelihoods that average predictions over augmentations still show a cold posterior effect.
rigor: empirical
provenance: published
source: "[[nabarro2022data]]"
locator: "Section 4.2 and Section 5"
assumes: ["[[CIFAR-10]]", "[[Augmentation distribution]]", "[[Principled data-augmentation likelihood]]", "[[Gradient-guided Monte Carlo sampling]]"]
shows: ["[[Cold posterior effect]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization]
review: draft
---

With a ResNet-20 on CIFAR-10 sampled by gradient-guided Monte Carlo, the cold posterior effect persists when data augmentation is built into a principled likelihood: averaging logits over the full augmentation orbit and averaging probabilities over finite or full orbits all show the effect. The exception is averaging logits over a finite orbit, which does not show the effect and is the worst-performing method.

```quote
The results are presented in Fig. 3. We replicate the finding that the CPE is largely absent without DA (dashed black line), and is present in the standard setup with DA at training time ($K_{\text{train}}=1$) but without augmentation at test time (solid black).
Further, we show that the CPE persists with principled DA likelihoods: averaging logits with full orbit (purple, top row), and averaging probabilities with finite and full orbits (green).
The best method overall appears to be averaging probabilities with a full orbit (dark green line, top row) at $T=0.001$, though averaging logits (dark purple lines) is better at $T=1$.

Surprisingly, the CPE is absent in one particular setting: averaging logits with a finite orbit (dashed purple line).
However, the relevance of this is unclear, as it is clearly the worst performing of all our approaches by quite some margin.
```

## Method

The source uses the ResNet-20 of Wenzel et al. (2020) and the experimental code and setup of Fortuin et al. (2021), combining a cyclical learning rate schedule, gradient-guided Monte Carlo, and the preconditioning and convergence diagnostics of Wenzel et al. (2020) (Section 4.2). It runs 60 cycles of 50 epochs, records one sample at the end of each of the last five epochs of a cycle for 300 samples total, and evaluates test log-likelihood and accuracy as functions of temperature for standard training-time augmentation and for the principled log-likelihoods with 8 training and 8 test samples (Section 4.2 and Figure 3). The transformations are those of Section 4.1; the likelihood is computed exactly in the finite-orbit setting and with a multi-sample lower bound in the full-orbit setting (Section 3.2).

## Remarks

- The source argues that the exception, averaging logits over a finite orbit, is a poor model and cannot explain the effect away.
- The source leaves the cause open between data curation and prior misspecification, and suggests that the absence of the effect without data augmentation may itself reflect a misspecified model that omits augmentation (Section 6).
