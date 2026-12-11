---
type: result
summary: In 2,187 convolutional networks on CIFAR-10, the spectral norm bound has a Kendall correlation of minus 0.537 with the generalization gap, negative within every hyperparameter axis, while the path norm is positive within every axis.
rigor: empirical
provenance: published
source: "[[jiang2020fantastic]]"
locator: "Section 4.2 and Table 2"
assumes: ["[[CIFAR-10]]", "[[Cross-entropy loss]]", "[[Training stops at a fixed cross-entropy]]", "[[Trained by momentum SGD, Adam or RMSProp]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization]
about: ["[[Empirical evaluation of generalization measures]]"]
review: draft
---

Train 2,187 convolutional networks on [[CIFAR-10]], varying seven hyperparameters with three values each — batch size, dropout probability, learning rate, depth, optimizer, weight decay and width — and stop each when the average [[Cross-entropy loss|cross-entropy]] on the training set reaches $0.01$. Let $\mu$ be a [[Generalization measure|generalization measure]], and let the [[Generalization gap (definition)|generalization gap]] of a model of the pool be its test risk minus its training risk. Then $\tau$ is Kendall's rank correlation between $\mu$ and the gap over all pairs of models of the pool, and $\Psi$ is $\tau$ computed within each hyperparameter axis and averaged over the seven axes. In this pool the source reports:

- The spectral measure it calls `Spectral orig`, which is the product of the squared spectral norms of the layers times the sum, over the layers, of the squared Frobenius norm divided by the squared spectral norm, over the squared margin, with the constants of the bound (its Eq. 26), has $\tau = -0.537$ and $\Psi = -0.434$. So within the pool a larger value of the measure accompanies a smaller gap, and $\tau$ is negative within every one of the seven axes, most strongly for depth, where it is $-0.908$.
- The Frobenius distance from initialization has $\tau = -0.263$ and $\Psi = -0.341$, and is negative within every axis except depth.
- The Frobenius norm of the parameters has $\tau = 0.073$ and $\Psi = 0.052$.
- The path norm has $\tau = 0.373$ and $\Psi = 0.311$, positive within every axis.
- The Fisher–Rao norm has $\tau = 0.078$ and $\Psi = 0.154$, and is strongly negative within the depth axis, where it is $-0.553$.

```quote
The most surprising observation here is that the spectral complexity is strongly negatively correlated with generalization, and negatively correlated with changes within every hyperparameter type. Most notably, it has strong negative correlation with the depth of the network, which may suggest that the largest singular values are not sufficient to capture the capacity of the model.
```

> [!notation]
> - $\tau$ — Kendall's rank correlation between a generalization measure and the generalization gap over all pairs of models of the pool.
> - $\Psi$ — the granulated Kendall coefficient: $\tau$ computed within one hyperparameter axis and averaged over the seven axes.

## Method

The pool is the grid of seven hyperparameters with three values each: batch size $\{32, 64, 128\}$, dropout probability $\{0, 0.25, 0.5\}$, learning rate (three values per optimizer), depth $\{2, 4, 8\}$ blocks, optimizer $\{$momentum SGD, Adam, RMSProp$\}$, weight decay $\{0, 10^{-4}, 5 \cdot 10^{-4}\}$ for momentum SGD and Adam and $\{0, 10^{-4}, 3 \cdot 10^{-4}\}$ for RMSProp, and width $\{192, 384, 768\}$ channels (Appendix A.3). Each model is a convolutional Network-in-Network with batch normalization, trained without data augmentation, and stopped at a training cross-entropy of $0.01$ (Section 3 and Appendix A.1). The paper repeats the whole grid five times and once on SVHN, and reports the same ordering in the appendix.

The measures are computed on each trained network. The spectral measure is Eq. 26 of Appendix C.2, built from the bound of Pitas et al. with the origin as the reference tensor. The path norm is the sum over the outputs of the logits of a network with squared weights at the input $1$ (its Eq. 44); the Fisher–Rao norm is the measure of Liang et al., a lower bound on the path norm (its Eq. 45). $\tau$ is defined in Eq. 2 and $\Psi$ in Eq. 5 of Section 2.2.

## Remarks

- The source writes `generalization` for the quantity the correlation is taken against, and its $\tau$ is computed against the generalization gap $L - \hat L$ (Section 1.2 and Eq. 2). A negative $\tau$ therefore means that the measure and the gap move in opposite directions, which is what the first bullet states.
- The source does not report the initialization of the networks. The note records that part of the setup as unreported.
- The source reports that an ablation on the models with zero weight decay leaves the negative correlation of the Frobenius distance from initialization in place, so that the correlation is not produced by weight decay alone (Section 4.2).
- The source reports that the spectral measure has the largest conditional mutual information with the gap of all the measures it studies, but that most of this predictive power comes from the depth of the network: the mutual information falls sharply once depth is conditioned on (Section 4.2).
- The SVHN replication is in Table 7 of the appendix; the source states that its results are consistent with those on CIFAR-10 without giving its numbers in the main text.
- The model count $2{,}187 = 3^7$ is the CIFAR-10 grid of Section 3; the paper's more than 10,000 models are the repeats and the SVHN runs, and the numbers above are from the main CIFAR-10 pool.