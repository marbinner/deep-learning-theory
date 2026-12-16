---
type: assumption
summary: "A model trained on root classification of a Zipf random hierarchy model classifies an input correctly if and only if all its input patches are resolvable."
axis: trajectory
source: "[[cagnetta2025learning]]"
locator: "Section 4.1, before Eq. (7)"
review: draft
---

For root classification on a [[Random hierarchy model with Zipf-distributed production rules|Zipf random hierarchy model]] of depth $D$ and branching factor $s$, a trained model classifies an input correctly if and only if all $s^{D-1}$ input patches of the input are resolvable, meaning that the correlations identifying the hidden feature that generated each patch can be detected from the training data. This is the approximation the source uses to derive the classification test error in Eq. (7), following [[Each production rule is learned when its effect on correlations is detectable|Assumption 3.1]].

```quote
To estimate the learning curve, we assume that, following 3.1, when $P\,{>}\,P^{*}_{k}$ the model can correctly classify data consisting of tuples with probability higher than $f_{k}$. In other words, the model classifies the input correctly if and only if all the $s^{L-1}$ input patches are resolvable.
```

## Remarks

- The source notes in a footnote that depending on the ratio $q/v^{s-1}$ the root may still be inferred without resolving all patches, and cites an optimal-decoder calculation for that case; when $q = v^{s-1}$, as in the experiments of Figures 2 and 3, changing one patch changes the root label with high probability, so all patches must be resolved.
- This condition is about the learned classifier, hence a condition on the trajectory, and is stated separately from the detectability assumption because it is an additional approximation.
