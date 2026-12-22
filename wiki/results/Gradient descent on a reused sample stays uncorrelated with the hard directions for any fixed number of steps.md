---
type: result
summary: "With a sample proportional to the dimension, the weights after any fixed number of full-batch gradient steps, and every function of them, have a limit that is uncorrelated with the hard directions of the target."
rigor: proved
kind: lemma
provenance: published
source: "[[montanari2026phase]]"
locator: "Lemmas 2.1 and 2.2"
assumes: ["[[Isotropic Gaussian covariates]]", "[[Multi-index target with a non-trivial hard subspace]]", "[[Fixed non-negative readout and bounded activation derivatives]]", "[[Loss with bounded first two derivatives in the prediction]]", "[[Trained hidden weights started uniformly on the unit sphere]]", "[[Full-batch training]]", "[[Proportional growth of the sample and the input dimension]]", "[[A fixed number of gradient steps as the dimension grows]]"]
uses: ["[[Hard subspace of a multi-index target]]", "[[Gradient descent (definition)]]"]
frameworks: ["[[Dynamical mean-field theory]]"]
models: ["[[Multi-index models]]", "[[Two-layer network]]"]
about: ["[[Data reuse in multi-index learning]]", "[[Learning the last hidden direction]]", "[[Effective dynamics of summary statistics]]"]
quantity: ["[[Order parameters of a teacher-student model]]"]
review: draft
---

Train the first layer of a two-layer network by full-batch gradient descent with a constant learning rate on one sample with $n/d \to \omega$, for any $\omega \in (0, \infty)$. For each fixed $t$, the empirical distribution over the input coordinates of the weights at steps $0, \dots, t$ and of the target directions converges to the law of a mean-field process. In this law, for every measurable function $\Phi$ of the weights at steps $0, \dots, t$ for which the mean exists,

$$\mathbb{E}\bigl[\Phi \cdot P_{\mathrm{H}}\, v\bigr] = 0 ,$$

where $v$ is the coordinate of the target directions and $P_{\mathrm{H}}$ projects on the [[Hard subspace of a multi-index target|hard subspace]].

```quote
Collectively, these lemmas establish that hard directions cannot be learned in constant time. Specifically, for each fixed time $t$, the iterates remain orthogonal to the hard directions.
```

> [!notation]
> - $\Phi$ — any function of the weights of all hidden units at one input coordinate at steps $0, \dots, t$.
> - $v$ — the vector of the entries of the target directions at one input coordinate, on the scale on which it is of order one.
> - $P_{\mathrm{H}}$ — the orthogonal projection on the hard subspace.

## Proof

Appendix B of the source. The convergence to the mean-field process restates a known theorem. For the second part, the projections of the inputs on the weights are a function of the label, of the easy projections and of randomness that is independent of the hard projections. The definition of the hard subspace then makes the correlation zero at every step, by induction.

## Remarks

- **How long it covers.** Any number of steps that is fixed while $n$ and $d$ grow. The source expects the hard directions to be learned, if at all, after order $\log d$ steps, and leaves this open.
- **What it adds.** The source points out that such a statement was known only for targets of which all directions are hard. That is the negative half of [[Two reused-batch gradient steps learn the complement of the polynomial-invisible subspace]]. Here the target may have easy directions too, and learning them does not reveal a hard one.
- The size of the sample does not matter as long as it is proportional to the dimension. The weights still move by a constant amount in these steps: they fit the training sample in part.
