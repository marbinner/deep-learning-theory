---
type: paper
title: "Just Train Twice: Improving Group Robustness without Training Group Information"
authors: [Evan Zheran Liu, Behzad Haghgoo, Annie S. Chen, Aditi Raghunathan, Pang Wei Koh, Shiori Sagawa, Percy Liang, Chelsea Finn]
year: 2021
venue: "Proceedings of the 38th International Conference on Machine Learning, PMLR 139:6781-6792"
arxiv: "2107.09044"
summary: "JTT trains an early-stopped ERM identification model, upweights its misclassified examples and retrains; without training group annotations it closes 75% of the ERM-to-group-DRO worst-group gap on four benchmarks."
review: draft
---

> [!notation]
> - $a$ — the spurious attribute of a data point, as in [[Groups given by label and spurious attribute]].
> - $T$ — the number of epochs the JTT identification model is trained for.
> - $E$ — the error set of JTT: the training examples the identification model misclassifies.
> - $\lambda_{\mathrm{up}}$ — the factor by which JTT upweights the examples of its error set; not the wiki's $\lambda$ for the penalty strength.

## What it shows## What it shows

- Defines worst-group error over pre-defined groups $(a, y)$ of a label and a spurious attribute, and gives the group DRO objective that uses training group annotations as an oracle (Section 3).
- Proposes JTT: train an ERM identification model for $T$ steps, take its error set $E$ of misclassified training examples, and train the final model by upweighting $E$ by a factor $\lambda_{\mathrm{up}}$, with all hyperparameters tuned on the worst-group validation accuracy (Section 4, Algorithm 1).
- Reports that JTT beats ERM, CVaR DRO and LfF on worst-group accuracy on Waterbirds, CelebA, MultiNLI and CivilComments-WILDS without training group annotations, closing $75\%$ of the gap between ERM and group DRO on average, at the cost of only $4.2\%$ average accuracy relative to the highest average accuracy on each dataset (Section 5.2, Table 1).
- Shows the error set is strongly enriched in the worst group: worst-group examples appear in it $2.2$x to $15.9$x more often than in the training data, with recall from $67.1\%$ to $96.9\%$ (Section 5.3, Tables 2–5).
- Shows that hyperparameters must be tuned for worst-group validation accuracy: tuning for average validation accuracy drops the worst-group test accuracy of JTT, CVaR DRO and LfF sharply (Section 5.4, Table 7).
- Shows that the error set must be held fixed: recomputing it dynamically during training, as CVaR DRO does, lowers both average and worst-group accuracy on Waterbirds (Section 5.5, Table 9).

## Limits

- JTT needs a small validation set with group annotations to tune $T$, $\lambda_{\mathrm{up}}$ and the model hyperparameters for worst-group accuracy; the source calls removing this reliance an important direction for future work (Sections 5.4 and 6).
- The identification model must be early-stopped: worst-group accuracy is high when $T$ is between $40$ and $60$ epochs on Waterbirds and drops when $T$ is too small or too large (Section 5.4, Figure 3).
- The analysis of why JTT works is empirical: the source lists a better theoretical understanding of when and why JTT works as future work (Section 6).
- On CivilComments, simple label balancing achieves comparable worst-group accuracy to group DRO, a caveat the source notes (Section 5.2).