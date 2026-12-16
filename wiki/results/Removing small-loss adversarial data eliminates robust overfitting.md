---
type: result
summary: "On CIFAR-10 with a pre-activation ResNet-18, removing small-loss adversarial training examples eliminates robust overfitting while removing large-loss examples does not."
rigor: empirical
provenance: published
source: "[[yu2022understanding]]"
locator: "Section 3.2 and Figures 1 and 2"
assumes: ["[[CIFAR-10]]", "[[Adversarial training]]", "[[Projected gradient descent adversary]]"]
unreported: [objective, initialization, regime]
shows: ["[[Robust overfitting (definition)]]"]
quantity: []
uses: []
models: []
architectures: ["[[Convolutional networks]]"]
about: ["[[Robust overfitting]]"]
review: draft
---

Train a pre-activation ResNet-18 on [[CIFAR-10]] by [[adversarial training]] against a ten-step [[projected gradient descent adversary]] with $\ell_\infty$ perturbation size $8/255$, and remove from training the adversarial examples whose loss falls in different ranges. Removing large-loss examples before robust overfitting occurs still leaves robust overfitting, whereas removing small-loss examples from the beginning eliminates it. The source also separates the small-loss examples present before the first learning-rate decay from those that enter the small-loss range after it, and reports that robust overfitting is mainly due to the transformed small-loss examples. The source says the small-loss examples are the adversarial data that no longer match the strength of the adversary as training progresses.

```quote
To answer Q2, we remove small-loss data within the specified loss range from the beginning of training. [...] we can observe that adversarial training without large-loss data still has a significant robust overfitting phenomenon [...] In contrast, adversarial training without small-loss data can eliminate robust overfitting [...] It is worth noting that the small-loss data contains two sources. [...] one is the original data before the learning rate decay (before 100th epoch), and the other is transformed from other loss ranges (after 100th epoch). [...] It is observed that robust overfitting is mainly due to these transformed small-loss data [...]
```

## Method

The main data-ablation experiment trains a pre-activation ResNet-18 on CIFAR-10 for 200 epochs with stochastic gradient descent, momentum 0.9, weight decay $5 \times 10^{-4}$, initial learning rate 0.1 divided by 10 at epochs 100 and 150, and ten-step projected gradient descent with perturbation size $8/255$ and step size $2/255$. Large-loss examples are removed before epoch 100, and small-loss examples are removed from the beginning. The source reports similar data-ablation results on CIFAR-100, SVHN, a Wide ResNet-34-10 and $\ell_2$ perturbations in its Appendix B.

## Remarks

- The statement is about the loss of each adversarial training example under the current model, not about the input-space margin of the example: a small loss is a proxy for the example being easy for the model, but the source does not measure decision-boundary margins.
- The source says the finding is empirical and does not prove that removing small-loss examples eliminates robust overfitting generally; its MLCAT method instead adjusts the loss of small-loss examples rather than dropping them ([[yu2022understanding]], Sections 3.3 and 4).
- The source also reports that robust overfitting is weak or absent for weak adversaries and significant for strong adversaries, across several datasets and architectures ([[yu2022understanding]], Section 3.1 and Appendix A).
