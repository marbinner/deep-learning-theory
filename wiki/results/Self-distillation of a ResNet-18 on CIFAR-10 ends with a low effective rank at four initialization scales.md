---
type: result
summary: A ResNet-18 trained by self-distillation with a stopped gradient and a learned predictor ends with an effective rank of about 1 to 61 out of 1024 at each of four initialization scales.
rigor: empirical
provenance: published
source: "[[arbel2026peira]]"
locator: "Appendix G.12 and Figure G.7"
assumes: ["[[CIFAR-10]]", "[[Initial weights multiplied by a factor between 0.01 and 10]]"]
unreported: [objective, algorithm]
uses: ["[[PEIRA objective]]", "[[Effective rank of a matrix (definition)]]"]
shows: ["[[Dimensional collapse]]"]
architectures: ["[[Convolutional networks]]"]
about: ["[[Non-contrastive self-supervised learning]]", "[[Partial collapse in self-supervised learning]]"]
review: draft
---

A ResNet-18 with a projector of $1024$ outputs is trained on [[CIFAR-10]] for 1000 epochs without labels, by self-distillation with a stopped gradient at the target and a learned predictor, from [[Initial weights multiplied by a factor between 0.01 and 10|weights multiplied at initialization by $0.01$, $0.1$, $1$ or $10$]]. At all four scales the second-moment matrix of the projector's outputs ends with an effective rank between about $1$ and $61$, where the effective rank is the exponential of the entropy of the normalized spectrum. The accuracy of a linear probe is $49.6\%$, $77.7\%$, $81.1\%$ and $46.0\%$ at the four scales. The same network trained on the [[PEIRA objective]] has an effective rank between $364$ and $467$ and a probe accuracy between $89.6\%$ and $91.7\%$ at the scales $0.01$, $0.1$ and $1$.

```quote
Its mean final accuracy ranges from $89.56\%$ to $91.65\%$, with effective rank $364$–$467$ and mean alignment $0.44$–$0.54$. [...] Self-distillation is substantially more sensitive to initialization: its mean accuracy is $77.69\%$ and $81.10\%$ at scales $0.1$ and $1$, respectively, but falls to $49.59\%$ at $0.01$ and $46.00\%$ at $10$. Across scales, its final effective rank remains approximately $1$–$61$ and mean alignment $0.009$–$0.070$, indicating pronounced dimensional collapse.
```

## Method

Both methods use a ResNet-18, a projector with $1024$ outputs, the same augmentations, batch size $256$ and three seeds. The means over the seeds are reported. Accuracy is that of a linear probe trained during pretraining on the features of the backbone, with no gradient into the backbone. The predictor of the self-distillation baseline is updated by an implicit regression step of size $0.01$ after each step of the encoder, whose learning rate is $0.001$. PEIRA uses $\lambda = 0.7$, an encoder learning rate of $0.04$ and gradient clipping, in two variants. One keeps a moving average of the second moment within the views and takes the one across the views from the mini-batch. The other keeps moving averages of both.

## Remarks

- The baseline is the authors' own version of self-distillation. It is not a run of SimSiam or BYOL as published. The appendix does not name its optimizer or the strength of its penalty.
- The two methods use different learning rates and different clipping. The source keeps settings specific to each method, and says of those of self-distillation that they improved its results. So the comparison is between two procedures with their own settings, and does not isolate the objective.
- PEIRA collapses too in one case. At the scale $10$ the variant with two moving averages stays near rank one, while the other recovers after a drop.
- At the smallest scale the accuracy varies strongly between seeds: $49.6\% \pm 24.1\%$.
- The source calls the result consistent with [[Collapse is a stable equilibrium of self-distillation with an optimal linear predictor]] (Section 6). The theorem is about exact predictors, continuous time and unrestricted encoders. It predicts that the start can decide between equilibria, and it does not predict the ranks measured here. The barrier in it is one for small starts, and the source offers no explanation for the low accuracy at the scale $10$.
- [[Effective rank of a matrix (definition)]] defines the entropy without the exponential.
