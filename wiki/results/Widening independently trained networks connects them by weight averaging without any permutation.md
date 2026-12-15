---
type: result
summary: On MLP models on MNIST and FashionMNIST and VGG-11 and ResNet-20 models on CIFAR-10, widening two independently trained models is by itself enough to connect them by weight averaging with no permutation, once the softmax is calibrated.
rigor: empirical
provenance: published
source: "[[ito2025really]]"
locator: "Sections 3 and 4, Figure 2 and Table 1"
assumes: ["[[CIFAR-10]]", "[[MNIST]]", "[[Fashion-MNIST]]", "[[Independent random initializations]]"]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
unreported: [objective, regime]
about: ["[[Permutation symmetry and model merging]]"]
review: draft
---

Train two copies of the same network independently on the same data, from [[Independent random initializations|independent initializations]], by first-order optimization: SGD for the VGG-11 and ResNet-20 models and Adam for the MLP models. Let $\theta_1$ and $\theta_2$ be the two networks and let $\theta_c$ be their weight average, the one at coefficient $c$ between them, $0 \le c \le 1$. Then, on the MLP trained on [[MNIST]] and [[Fashion-MNIST]] and the VGG-11 and ResNet-20 trained on [[CIFAR-10]], once the width is large enough the [[Loss barrier along a linear path|loss barrier]] between $\theta_1$ and $\theta_2$ falls to nearly zero with no permutation at all, provided the softmax is calibrated by an inverse temperature (Table 1, whose barriers are all measured on calibrated losses). The merged model's output then matches that of an ensemble of the two original models: the paper calls this layerwise exponentially weighted connectivity (LEWC), $Z^{(l)}_c = c^l Z^{(l)}_1 + (1-c)^l Z^{(l)}_2$ for every layer $l$, where $Z^{(l)}$ is the output of layer $l$.

```quote
In this work, we empirically demonstrate that, even without any permutations, simply widening the models is sufficient for achieving LMC when using a suitable softmax temperature calibration. [...] Specifically, we introduce layerwise exponentially weighted connectivity (LEWC), which states that the output of each layer of the merged model can be represented as an exponentially weighted sum of the outputs of the corresponding layers of the original models.
```

> [!notation]
> - $Z^{(l)}_1$, $Z^{(l)}_2$, $Z^{(l)}_c$ — the output of layer $l$ of the two independently trained models and of their weight average, as a function of the input; the source writes them `$f_\ell$` with `$\ell$` the layer index.
> - $c$ — the interpolation coefficient of the weight average; the source writes it `$\lambda$`, which the wiki reserves for the weight-decay strength.

## Method

The source trains MLP, VGG-11 and ResNet-20 models on MNIST, FashionMNIST and CIFAR-10, from independent initializations — the MLP with Adam, VGG-11 and ResNet-20 with SGD — and averages their weights at $c = 1/2$ without any permutation. It reports the accuracy and the calibrated loss barrier (the loss after temperature scaling of the logits by an inverse temperature estimated on 20% of the test set), as the width multiplier grows from $1\times$ (Figure 1, Figure 2, Table 1). It verifies LEWC by measuring the cosine similarity between the merged model's layer output and the unweighted average of the two original models' layer outputs, which rises with width (Figure 3); the $(1/2)^{\ell}$ factor of the exponentially weighted sum drops out, since cosine similarity is invariant to positive scaling. The paper explains it by weak additivity for ReLU activations and reciprocal orthogonality, which it attributes first to the growth of the intermediate dimensionality and second to the low rank that widening induces (Sections 5.1-5.3).

## Remarks

- The source writes the two models as `$\bm{\theta}_a$` and `$\bm{\theta}_b$`, the merged model as `$\bm{\theta}_c$`, the layer output as `$f_\ell$`, the barrier as `$B$` and the interpolation coefficient as `$\lambda$`; this note writes $\theta_1$, $\theta_2$, $\theta_c$, $Z^{(l)}$, the [[Loss barrier along a linear path|loss barrier]] and $c$, because $\theta$, $f$, $B$ and $\lambda$ already have one meaning each in the wiki. The source calls its own setup "stochastic gradient descent" in Appendix B, but trains the MLP with Adam and VGG-11 and ResNet-20 with SGD; this note says first-order optimization and names the optimizer of each model.
- The source itself says that "widening the model itself may play a more critical role in achieving LMC than increasing the number of possible permutations" (Section 1), and that "even without aligning models to the same loss basin via permutation, sufficiently widening the models naturally places them within the same basin in terms of test accuracy" (Section 1). It states the conjecture of [[entezari2022role]] itself, as its Conjecture 1.1, and its finding that widening alone reaches LMC bears on that conjecture; whether widening removes the need for the permutation is the writer's reading — the source never says permutation is not the mechanism, and never compares its result with the conjecture beyond stating it.
- The findings are empirical and confined to standard image classification with relatively simple architectures, since LEWC typically needs larger width multipliers than permutation-based merging; the paper leaves larger-scale models and other modalities to future work (Section 6).
- The source reports the loss barrier only after the softmax is calibrated by an inverse temperature, and reports that the raw test loss does not fall to that of the originals although the accuracy does, because scaling the logits changes the cross-entropy loss without changing the predicted labels (Section 3.1, Figure 2); it does not report an uncalibrated loss barrier. At the widths of Table 1 ($16\times$ for the MLP, $16\times$ for VGG-11, $32\times$ for ResNet-20) the accuracy barrier without the permutation is $0.519\%$ for the MLP on MNIST but $2.467\%$, $1.308\%$ and $2.694\%$ on the other three settings (Table 1); in Appendix F.3 the barrier becomes nearly zero at large width with or without the permutation (Figure 17).