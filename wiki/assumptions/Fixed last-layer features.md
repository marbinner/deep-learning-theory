---
type: assumption
summary: The layers before the classifier are held fixed, so only the last-layer weights and bias are trained.
axis: algorithm
source: "[[papyan2020prevalence]]"
locator: "Proposition 1"
review: draft
---

The parameters of the network before the last layer are fixed, so the last-layer feature $h(x)$ of an input $x$ does not change during training. Only the last-layer weights $W^{(L)} \in \mathbb{R}^{C \times m}$ and the bias $b^{(L)} \in \mathbb{R}^C$ are trained.

> [!notation]
> - $C$ — the number of classes.
> - $h$ — a last-layer feature vector.

## Remarks

This is the setting of the classical analysis of the last-layer classifier, which [[papyan2020prevalence]] restate as their Proposition 1 and then combine with the neural-collapse properties. It is the opposite of the [[Unconstrained last-layer features|unconstrained last-layer features]] in one respect: there the features move freely and the classifier is trained jointly with them. The two settings are used for different claims on this page and are not interchangeable.
