---
type: definition
kind: quantity
aliases: [Adversarial classification error, Robust misclassification probability]
summary: The probability that a classifier misclassifies some input of the perturbation ball around a fresh example, the worst case over the allowed perturbations.
source: "[[chen2021benign]]"
locator: "Section 1"
review: draft
---

Let $\mathcal{D}$ be a distribution on $\mathbb{R}^d \times \{-1, 1\}$, let $f$ be a classifier predicting a label in $\{-1, 1\}$, and let $x + \mathcal{S}$ be the set of allowed perturbations of the input $x$, the [[Adversarial perturbation|perturbation set]] of radius $\varepsilon$ around it. The **adversarial risk** of $f$ is the probability that a fresh example is misclassified somewhere in its perturbation ball,

$$R_{\mathrm{adv}}(f) = \mathbb{P}_{(x, y) \sim \mathcal{D}}\bigl[ \exists\, x' \in x + \mathcal{S} \ \mathrm{such\ that}\ f(x') \ne y \bigr].$$

It is always at least the [[Robust classification error|standard classification error]] of the same classifier, since the event it measures contains the event of misclassifying the input itself; the difference between the two is what a classifier that is right on every ball does not pay.

> [!notation]
> - $R_{\mathrm{adv}}$ — the adversarial risk of a classifier: the probability that some input of the perturbation ball around a fresh example is misclassified.

```quote
The adversarial risk measures the misclassification rate of the target classifier under the presence of $\ell_{p}$-norm adversarial perturbations. It is easy to observe that the adversarial risk is always larger than standard risk as it requires the classifier to correctly classify the data examples within the entire local $\ell_{p}$ norm ball.
```

## Remarks

- The source defines it for the $\ell_p$ ball of radius $\varepsilon$ around each input, with $p \ge 1$ (Section 1 of the source); this note writes the perturbation set as $x + \mathcal{S}$, as [[Adversarial training]] does, so that the same set serves every norm.
- The quantity differs from the [[Robust classification error|robust classification error]] only in its wording: that note defines the probability that some input within the allowed perturbation of a fresh example is misclassified, which is the same event. Both names are in use; the sources of this wiki's robustness results call it the robust classification error, and [[chen2021benign]] calls it the adversarial risk.
- The adversarial risk is not the quantity that [[Adversarial training]] minimizes: that is the expected worst-case loss over the perturbation set, a function of the loss, while the adversarial risk here is a misclassification probability. A small adversarial risk says the classifier is right on every ball; a small worst-case loss says the loss is small on every ball, which under a loss that separates the classes is the same statement in the limit.
