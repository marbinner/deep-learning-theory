---
type: result
summary: "On Waterbirds, CelebA and MultiNLI, raising the L2 penalty until the model no longer fits the training data, or stopping training early, lets group DRO reach worst-group test accuracies far above ERM's, at a small cost in average accuracy."
rigor: empirical
provenance: published
source: "[[sagawa2020distributionally]]"
locator: "Section 3.2 and Table 1"
assumes: ["[[Groups given by label and spurious attribute]]", "[[A penalty strong enough to prevent a perfect fit of the training data]]"]
unreported: [initialization]
models: []
architectures: []
shows: []
quantity: ["[[Worst-group risk]]"]
review: draft
---

Train the models of [[Training to convergence lets both ERM and group DRO fail on the worst group]] — a [[ResNet-50]] on Waterbirds and CelebA, a [[BERT]] on MultiNLI, groups as in [[Groups given by label and spurious attribute]] — but stop before the perfect fit of [[Training to convergence with default regularization]], either by raising the $\ell_2$ penalty of the [[Group distributionally robust optimization objective]] to $\lambda = 1.0$ (Waterbirds) and $\lambda = 0.1$ (CelebA) or by early stopping. Then no model fits the training data perfectly, the generalization gap of every group shrinks, and the two objectives make different training trade-offs: ERM sacrifices worst-group training accuracy ($35.7\%$ and $40.4\%$ on Waterbirds and CelebA under the strong penalty) and keeps poor worst-group test accuracy, while group DRO keeps high worst-group training accuracy ($97.5\%$ and $93.4\%$) and reaches high worst-group test accuracy — from $21.3\%$ to $84.6\%$ on Waterbirds and $37.8\%$ to $86.7\%$ on CelebA under the strong penalty, and from $6.7\%$ to $86.0\%$, $25.0\%$ to $88.3\%$ and $66.0\%$ to $77.7\%$ under early stopping on Waterbirds, CelebA and MultiNLI — while average accuracy stays high, dropping by only $1$–$3\%$ for DRO under early stopping.

```quote
Here, we study if increasing regularization strength—until the models no longer perfectly fit the training data—can rescue worst-case performance. [...] In contrast, DRO models attain high worst-group training accuracy ($97.5\%$ and $93.4\%$ on Waterbirds and CelebA). The small generalization gap in the strong-$\ell_{2}$-penalty regime means that high worst-group training accuracy translates to high worst-group test accuracy, which improves over ERM from $21.3\%$ to $84.6\%$ on Waterbirds and from $37.8\%$ to $86.7\%$ on CelebA. [...] As with strong $\ell_{2}$ penalties, curtailing training reduces the generalization gap and prevents models from fitting the data perfectly. In this setting, DRO also does substantially better than ERM on worst-group test accuracy, improving from $6.7\%$ to $86.0\%$ on Waterbirds, $25.0\%$ to $88.3\%$ on CelebA, and $66.0\%$ to $77.7\%$ on MultiNLI.
```

## Method

The source grids over the $\ell_2$ penalty strength and the number of epochs, picks the model with the highest worst-group validation accuracy, and reports the average and worst-group test accuracies (Section 3.2, Appendix C.2). Under a strong $\ell_2$ penalty it trained with the same settings as the unregularized run, only with $\lambda$ raised; early stopping trains for a fixed small number of epochs, tuned on worst-group validation accuracy.

## Remarks

- The mechanism the source gives is the generalization gap: with the perfect fit prevented, the gap shrinks on every group, so high worst-group training accuracy translates into high worst-group test accuracy, and the two objectives differ in which training accuracy they sacrifice (Section 3.2, "Discussion").
- The strong penalty is not uniformly effective: on MultiNLI, increasing the $\ell_2$ penalty on BERT gave similar or worse robust accuracies than the default model, so only early stopping helped there (Section 3.2).
- [[liu2021just]] reaches the same conclusion from the other side: its identification model is early-stopped ERM, and its worst-group accuracy peaks when the identification model is early-stopped enough to misclassify the worst-group examples (Section 5.3, Figure 3). [[lu2022importance]] trains fully-trained networks with per-group temperatures, which change the margins the minimum-norm problem imposes (its Theorem 1), and leaves early stopping to future work (its Section 3.3).