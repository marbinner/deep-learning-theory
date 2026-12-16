---
type: result
summary: "On the contest models, within every fixed-depth subgroup the mean spectral exponent falls and the log spectral norm rises with test accuracy, but pooling depths reverses both trends on Task2."
rigor: empirical
provenance: published
source: "[[martin2021postmortem]]"
locator: "Section 4.2, Figures 4 and 5"
assumes: ["[[CIFAR-10]]", "[[SVHN]]", "[[The contest models are VGG-like or Network-in-Network convolutional networks]]", "[[Contest solver and regularization hyperparameters vary at fixed depth]]"]
unreported: [initialization, regime]
shows: ["[[Heavy-tailed self-regularization]]"]
quantity: ["[[Power-law exponent of a weight spectrum]]"]
frameworks: ["[[Random matrix theory]]"]
architectures: ["[[Convolutional networks]]"]
about: ["[[Heavy-tailed self-regularization]]", "[[Heavy tails and predictive quality]]"]
review: draft
---

For the 96 VGG-like contest models trained on [[CIFAR-10]] (Task1) and the 54 contest models with stacked $1\times 1$ convolutional layers trained on [[SVHN]] (Task2), fitted within each subgroup of fixed depth as the solver and regularization hyperparameters of Table 4 vary, the mean fitted power-law exponent decreases as test accuracy increases and the mean log spectral norm increases as test accuracy increases — the source notes some fits are poor and names one possible exception, the Task2 6xx group, which it argues is overtrained. When all depths of a task are pooled, the directions change differently in the two tasks: for Task1 the exponent still decreases and the log spectral norm still increases with test accuracy, while for Task2 the exponent increases and the log spectral norm decreases with test accuracy. The source calls the Task2 reversal a Simpson's paradox: the relationship between either metric and test accuracy reverses sign when models of different depth are aggregated.

```quote
From Figure 4, for each model sub-group, the LogSpectralNorm increases with increasing model quality.
For Task1, the LogSpectralNorm increases when all models are considered together; but
for Task2, the LogSpectralNorm decreases when all models are considered together, exhibiting a clear Simpson’s paradox.

From Figure 5, for each model subgroup, the Alpha decreases with increasing model quality.
For Task1, the Alpha decreases when all models are considered together; but
for Task2, the Alpha increases when all models are considered together, exhibiting a clear Simpson’s paradox.
```

> [!notation]
> - $\alpha$ — the power-law exponent fitted to a layer's empirical spectral density, as in [[Power-law exponent of a weight spectrum]].
> - $\tau$ — Kendall's rank correlation between a metric and the reported test accuracy.
> - $\mathbf{W}$ — the weight matrix of one layer of the network.

## Method

Each layer's weight matrix is reduced to its empirical spectral density of the eigenvalues of its normalized correlation matrix, the tail is fitted with a power law as in [[The weight matrices of trained networks have heavy-tailed eigenvalue spectra]], and two layer averages are formed: `Alpha`, the mean exponent $\alpha$, and `LogSpectralNorm`, the mean of $\log_{10}\lambda_{\max}$ (written in the source as the mean of $\log_{10}\lVert\mathbf{W}\rVert_{2}^{2}$). Test accuracy is the accuracy reported by the contest for each pretrained model. The source regresses test accuracy on each metric and reports $R^2$ and Kendall-$\tau$ both overall and separately in each fixed-depth subgroup (Section 4.2, Figures 4 and 5; Appendix E, Tables 5 and 6). The source does not retrain the models or open the contest data; the training protocols and accuracies are taken as given.

## Remarks

- The paradox is a statement about a heterogeneous model corpus, not about a single training run: depth varies between subgroups and solver hyperparameters vary within them, so pooling observations confounds the architecture change with the hyperparameter change. The fit is descriptive; the source measures no mechanism by which depth or regularization would produce either trend.
- For Task2, both the shape metric and the scale metric reverse when the subgroups are pooled, while for Task1 neither does. The source's reading is that the scale metric tracks coarse architecture changes such as depth and the shape metric tracks fine hyperparameter changes, and that their conflicting directions across subgroups explain why a single metric can look successful or useless depending on how the data are partitioned (Section 4.3).
