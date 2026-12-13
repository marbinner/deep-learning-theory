---
type: result
summary: "Trained from unit-scale weights on the product of two input coordinates, a two-layer ReLU network fits the data while its first-layer Gram matrix correlates at only 0.68 with its average gradient outer product."
rigor: empirical
provenance: original
author: "Claude Opus 5.5 (claude-opus-5-5)"
date: "2026-12-13"
experiment: neural-feature-ansatz-two-layer
assumes: ["[[Gaussian inputs with an isotropic covariance]]", "[[Multi-index model (definition)]]", "[[Bias-free fully connected ReLU network]]", "[[Gaussian initialization of both layers of a two-layer network]]", "[[Squared loss]]", "[[Gradient descent (definition)]]"]
contradicts: ["[[Neural feature ansatz]]"]
uses: ["[[Neural feature matrix]]", "[[Average gradient outer product (definition)]]"]
about: ["[[Average gradient outer product]]", "[[Feature learning in deep non-linear networks]]"]
review: draft
---

Take the setting of [[From a small start a two-layer ReLU network trained on a two-index target satisfies the neural feature ansatz most closely when its loss first falls]]. There are $n = 200$ [[Gaussian inputs with an isotropic covariance|isotropic Gaussian inputs]] in dimension $d = 10$, labelled by $x_1 x_2$, a [[Multi-index model (definition)|target that depends on two directions]]. The network is a [[Bias-free fully connected ReLU network|two-layer ReLU network without biases]] of width $m = 32$, trained by full-batch [[Gradient descent (definition)|gradient descent]] on the [[Squared loss|squared loss]]. Start it instead from [[Gaussian initialization of both layers of a two-layer network|independent normal weights of variance $1/d$ in the first layer and $1/m$ in the second]].

The network fits the training data: its loss falls below $1\%$ of its start within about $1000$ steps. Its [[Neural feature matrix|neural feature matrix]] $N^{(1)} = W^\top W$ still does not become proportional to the [[Average gradient outer product (definition)|average gradient outer product]] $G$, against the [[Neural feature ansatz|neural feature ansatz]]. After $6000$ steps, the Pearson correlation of their entries, averaged over four starts, is $0.68$. With the starting weights subtracted from the first layer, as the source of the ansatz does, it is $0.61$. The untrained network gives $0.52$, and the same four starts scaled down by ten reach $0.93$.

## Method

The experiment is `neural-feature-ansatz-two-layer`, described with its data, training and measure in [[From a small start a two-layer ReLU network trained on a two-index target satisfies the neural feature ansatz most closely when its loss first falls]]. The starting weights here are the same four draws (seeds $101$ to $104$) at scale $1$ instead of $0.1$. The findings for this note are that both correlations at the end of training, without and with the starting weights subtracted, are at most $0.75$.

## Remarks

- The source of the ansatz reports that the correlation is higher for networks started near zero, across five scales of the starting weights on 121 tabular tasks ([[radhakrishnan2022mechanism]], Appendix Fig. 11). This experiment shows the same direction in a setting small enough to rerun. At unit scale, the gap is large enough that the network learns its target without the ansatz holding in any useful sense: the correlation is little above that of the untrained network.
- Subtracting the starting weights does not restore the alignment: the change of the first layer correlates with $G$ less than the trained layer itself does.
- The ansatz as stated is about trained networks in general. Read that way, this note is a counterexample at finite size. Read as a statement about the regime of feature learning, which the source names as where the alignment is strongest, it is consistent with it.
