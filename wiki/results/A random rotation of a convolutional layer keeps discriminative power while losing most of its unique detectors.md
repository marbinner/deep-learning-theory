---
type: result
summary: "A random orthogonal rotation of the 256-dimensional representation of AlexNet's conv5 layer, trained on Places205, leaves the discriminative power of the representation unchanged while the number of unique detectors drops by 80%."
rigor: empirical
provenance: published
source: "[[bau2017network]]"
locator: "Section 3.2"
assumes: []
unreported: [initialization, objective, algorithm]
shows: []
quantity: []
uses: []
models: []
architectures: ["[[Convolutional networks]]"]
about: ["[[Feature visualization]]"]
review: draft
---

On the 256 convolutional units of [[Convolutional networks|AlexNet's conv5 layer]] trained on the Places scene dataset with 205 categories (Places205), a random orthogonal transformation $Q$ drawn uniformly from $SO(256)$ and applied to the representation leaves the discriminative power of the representation exactly the same — the network that follows the rotated representation can be built from the original one by composing it with $Q$ transposed — while the number of unique detectors of the representation, counted by [[bau2017network|network dissection]] as the number of visual concepts aligned with units above an intersection-over-union threshold, is 80% fewer than before. Smaller rotations along the minimal geodesic from the identity to $Q$ lose detectors gradually as the rotation grows. The source reads this as evidence against the hypothesis that interpretable alignments are the default under any change of basis, and in favour of the hypothesis that learning converges to a special basis in which explanatory factors align with individual units.

```quote
We begin with the representation of the 256 convolutional units of AlexNet conv5 trained on Places205 and examine the effect of a change in basis. [...] Denoting AlexNet conv5 as $f(x)$, we find that the number of unique detectors in $Qf(x)$ is 80% fewer than the number of unique detectors in $f(x)$. Our finding is inconsistent with hypothesis 1 and consistent with hypothesis 2. [...] Each rotated representation has exactly the same discriminative power as the original layer. [...] We conclude that interpretability is neither an inevitable result of discriminative power, nor is it a prerequisite to discriminative power. Instead, we find that interpretability is a different quality that must be measured separately to be understood.
```

> [!notation]
> - $Q$ — the random orthogonal transformation drawn uniformly from $SO(256)$, applied to the representation.
> - $\alpha$ — the degree of rotation along the minimal geodesic from the identity to $Q$, from $0$ to $1$.

## Method

The source rotates the representation of conv5 by a random orthogonal transformation $Q$ drawn uniformly from $SO(256)$ by applying Gram-Schmidt to a normally distributed matrix with positive-diagonal right-triangular factor, and measures interpretability as the number of unique detectors: the number of unique visual concepts of the Broden dataset that a unit of the representation detects, a unit counting as a detector of a concept when the intersection over union between its top-quantile activation map and the concept's annotation mask exceeds $0.04$ (Section 2.2). The discriminative power is unchanged by construction: the source builds a network that reads the rotated representation through the function that read the original one, composed with $Q$ transposed, and it processes the rotated representation exactly as the original network processes the original one. The same rotation is then turned into a continuous path, the fractional powers $Q^{\alpha}$ for $0\leq\alpha\leq1$, chosen to form the minimal geodesic from the identity to $Q$ and computed with a Schur decomposition, and the number of unique detectors is measured along it (Figure 4).

## Remarks

- The measure of interpretability is tied to the Broden dataset: a unit that detects a concept absent from the dataset does not score well (Section 2.2), and the source notes that human annotators and the automatic method sometimes give different descriptions of the same unit (Section 3.3).
- The experiment is on one representation — the conv5 layer of an AlexNet trained on Places205 — and the measure is the number of unique detectors; the source does not report whether the same loss of detectors under rotation happens in other layers, architectures or datasets.
- The data is the Places scene dataset with 205 categories (Places205, 2.4 million images), which the source names but which has no note of its own in the wiki and no hub plans; it is named in words rather than linked, and the data part of the setup is left out for that reason rather than filled in with the different Places365 dataset.
- The finding says what the rotation does to the interpretability of a trained representation; it does not by itself say why training converges to an axis-aligned basis, which is the hypothesis the source favours.
- The result is empirical: the 80% figure is what the source measured on this representation, not a bound that holds for every rotation or every network.