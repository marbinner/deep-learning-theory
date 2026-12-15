---
type: conjecture
summary: The shift from CIFAR-10 to CIFAR-10.1, and the others like it, has the 1%-approximate correlation property for models trained by empirical risk minimization on the original distribution, with the transform a line in the probit domain.
status: open
provenance: published
source: "[[miller2021accuracy]]"
locator: "Conjecture 1"
assumes: ["[[CIFAR-10]]", "[[Empirical risk minimization]]"]
independent-of: [initialization, objective, regime]
about: ["[[Accuracy on the line]]", "[[Distribution shift]]"]
uses: ["[[Correlation property]]"]
models: []
architectures: []
review: draft
---

The distribution shift from CIFAR-10 to CIFAR-10.1 — and the shifts of the same kinds, ImageNet → ImageNet-V2 and FMoW-WILDS — has the [[Correlation property|1%-approximate correlation property]] under the loss function accuracy and the transform

$$\gamma(l) = \Phi\bigl(\text{slope} \cdot \Phi^{-1}(l) + \text{offset}\bigr)$$

for models trained by [[Empirical risk minimization|empirical risk minimization]] on the respective training distribution, where $\Phi$ is the standard normal CDF and slope and offset are fixed for the shift. The restriction to models trained on in-distribution data matters: ImageNet models applied to CIFAR-10 zero-shot follow a different trend (Section 5 of the source).

> [!notation]
> - $\Phi$ — the cumulative distribution function of the standard normal distribution; $\Phi^{-1}$ is the probit transform.

```quote
The distribution shift from CIFAR-10 to CIFAR-10.1 (or ImageNet to ImageNet-V2, or FMoW-WILDS, etc.) has the 1%-approximate correlation property with loss function accuracy and transform

$$\gamma(l)\;=\;\Phi\left(\text{slope}\cdot\Phi^{-1}(l)+\text{offset}\right)$$

for models that are trained with empirical risk minimization (ERM) on the respective training distribution.
```

## Remarks

- The source's own evidence: experiments with a wide range of ERM models "give evidence for these conjectures, but are not ultimate proof" (Section 9). The 1% is the error parameter α of the approximate correlation property in Conjecture 1; the trend fits of Table 1 are its evidence, not its proof.
- The conjecture is about ERM models only. Nearest neighbours follow the same trend on several shifts, and robustness interventions (adversarial training, data augmentation, distributionally robust optimization) do not improve over ERM baselines on ImageNet-V2, ObjectNet and FMoW-WILDS; but a model that interpolates between a CIFAR-10 model on the trend and a random classifier lies above it (Section 9).
- The source leaves two questions open: which pairs of distributions have the correlation property for ERM models (Question 1), and which models satisfy it for a given shift (Question 2).