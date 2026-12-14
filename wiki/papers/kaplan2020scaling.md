---
type: paper
title: "Scaling laws for neural language models"
authors: [Jared Kaplan, Sam McCandlish, Tom Henighan, Tom B. Brown, Benjamin Chess, Rewon Child, Scott Gray, Alec Radford, Jeffrey Wu, Dario Amodei]
year: 2020
venue: "arXiv preprint"
arxiv: "2001.08361"
summary: Fits power laws to the cross-entropy loss of Transformer language models in parameters, dataset size and compute, and derives the compute-optimal allocation from them.
review: draft
---

## What it shows

- For decoder-only Transformer language models trained on WebText2, the test loss falls as a power law in each of three quantities, when the other two do not limit it: the number of non-embedding parameters `N`, the dataset size `D` in tokens, and the compute budget `C` adjusted for the critical batch size. The fits span six orders of magnitude in `N`, two in `D` and eight in `C`.
- The exponents are small: `alpha_N ≈ 0.076`, `alpha_D ≈ 0.095` and `alpha_C^min ≈ 0.050` in the summary equations (1.1) to (1.3); fitting the joint law of Eq. (1.5) to the same runs gives `alpha_D = 0.103` (Table 2).
- A single equation, `L(N,D) = [(N_c/N)^(alpha_N/alpha_D) + D_c/D]^(alpha_D)`, fits the joint dependence on model size and dataset size, so that the excess loss from overfitting depends on `N` and `D` mainly through the combination `N^(alpha_N/alpha_D)/D`.
- The authors derive from a fit of the learning curves that, under a fixed compute budget and with no other constraint, the optimal allocation is `N ∝ C^0.73`, `B ∝ C^0.24` for the batch size, `S ∝ C^0.03` for the number of steps and `D ∝ C^0.27`: spend most of a growing budget on larger models and stop well before convergence.
- Performance depends very weakly on depth, width, the number of attention heads and the feed-forward dimension once the non-embedding parameter count is fixed, and the loss on other text distributions improves in parallel with the loss on WebText2.

## Limits

- The paper offers no theory for the exponents. Its Appendix C says that "at present we do not have a solid theoretical understanding for any of our proposed scaling laws", and that the scaling with dataset size at very large model size "remains mysterious".
- The numerical scales `N_c`, `D_c` and `C_c` depend on the tokenizer and vocabulary and "do not have a fundamental meaning" (Section 1.2).
- The fits are poor for the smallest datasets, where an epoch is 40 parameter updates, and the authors did not tune regularization or data augmentation (Appendix C).
- All runs used one learning-rate schedule and a fixed number of steps, $2.5\times 10^5$; [[hoffmann2022training]] read this as a fixed number of training tokens, and argue that it makes the intermediate losses overestimates and contributes to the conclusion that model size should grow faster than training data size.
