---
type: conjecture
summary: "Models trained to represent the world, whatever their architecture, objective or data modality, converge to a shared representation of the underlying reality as they scale in size, data and task diversity."
status: open
provenance: published
source: "[[huh2024platonic]]"
locator: "Figure 1 and Section 1"
assumes: []
independent-of: []
about: ["[[Representational similarity]]"]
review: draft
---

Different models are all trying to arrive at a representation of reality: there exists an underlying reality $Z$, measured through sensors such as a camera and other projections of those measurements such as text, and representation learning algorithms that find vector embeddings statistically modeling these measurements produce embeddings derived from $Z$ and therefore aligned. As models are trained on more data and for more tasks, their representations capture more information about $Z$, so the alignment between their embeddings increases toward a convergent point as a function of scale. The authors call the converged hypothetical representation the "platonic representation", after Plato's Allegory of the Cave.

```quote
We conjecture that representation learning algorithms will converge on a shared representation of $Z$, and scaling model size, as well as data and task diversity, drives this convergence. [...] Our central hypothesis, stated above in Figure 1, is that there is indeed an endpoint to this convergence and a principle that drives it: different models are all trying to arrive at a representation of reality, meaning a representation of the joint distribution over events in the world that generate the data we observe. [...] Representation learning algorithms find vector embeddings that statistically model the various measurements and projections. The resulting vector embeddings are all derived from the underlying reality in $Z$ and thereby become aligned. As models are trained on more data and for more tasks, they require representations that capture more and more information about $Z$, and hence alignment toward $Z$ increases toward a convergent point as a function of scale.
```

> [!notation]
> - $Z$ — the underlying reality: the joint distribution over events in the world that generate the observed data, which the authors name for the latent variable in their figure.

## Remarks

- The hypothesis is a position paper's conjecture, not a theorem: the source assembles measured convergence trends from other papers and its own cross-modal measurements, and no result connects alignment to scale or to a shared endpoint. The paper's own formal account of the endpoint ([[huh2024platonic]], Section 4) presents the [[Pointwise mutual information kernel]] as one concrete candidate for the platonic representation, not as the definition.
- The alignment the hypothesis speaks of is measured by a similarity metric over the kernels a representation induces; the paper uses a mutual nearest-neighbour metric over paired datasets to compare representations across modalities ([[huh2024platonic]], Section 2, Preliminaries).
- The source states its own limitations in Section 6: different modalities may carry information the other never has, the idealized argument holds only for bijective projections of $Z$, and the alignment measured so far is partial — the paper's best cross-modal alignment scores are well below one.
- [[ziyin2025proof]] proves the perfect platonic representation hypothesis in an idealized solvable model: for [[Embedded deep linear network|embedded deep linear networks]] trained by stochastic gradient descent on invertible views of one dataset, every layer of every network is [[Perfect layer alignment|perfectly aligned]] ([[Every layer of an embedded deep linear network trained by SGD is perfectly aligned]]).