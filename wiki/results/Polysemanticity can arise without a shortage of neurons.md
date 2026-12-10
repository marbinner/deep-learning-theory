---
type: result
summary: In a tied-weight autoencoder with at least as many neurons as features, an l1 penalty or hidden-layer noise can produce polysemantic neurons even though a monosemantic solution exists.
rigor: empirical
provenance: published
source: "[[lecomte2023causes]]"
locator: "Sections 2.5 and 3"
shows: ["[[Polysemanticity]]"]
about: ["[[Superposition]]", "[[Polysemanticity]]"]
review: draft
---

Consider a shallow autoencoder with $N$ features, $m \ge N$ hidden units, tied weights $A \in \mathbb{R}^{N \times m}$, no biases, a ReLU on the output, and the $N$ standard basis vectors as data, so that the output is $\varphi(AA^\top x)$ with $\varphi$ the ReLU activation. A monosemantic solution exists: each feature can have a hidden unit of its own.

The paper shows that an $\ell_1$ penalty on the hidden activations, with strength $\lambda$, produces a winner-take-all dynamic. By chance, some features start with their largest weight in the same hidden unit; training then strengthens the overlap. The predicted number of polysemantic neurons is about $N^2/(4m)$, and experiments with $N = 256$ and $m$ from 256 to 4096 follow this trend. Hidden-layer noise with negative excess kurtosis produces sparsity and polysemanticity through an implicit penalty.

> [!notation]
> - $A$ — the tied encoder and decoder weight matrix of the auxiliary autoencoder.
> - $N$ — the number of features.

## Method

The weights are initialized as independent normal random variables with mean zero and standard deviation of order $1/\sqrt{m}$, and the penalty strength satisfies $\lambda \le 1/\sqrt{m}$ so that training does not kill all weights immediately. The paper trains the autoencoder and counts neurons that represent more than one feature. For the noise experiment it varies the noise distribution and magnitude and measures the fourth norm of the encodings as a proxy for sparsity.

## Remarks

The paper calls this *incidental polysemanticity* and presents it as a second, non-mutually exclusive origin story of polysemanticity. It does not measure how much of the polysemanticity in large trained networks is incidental rather than caused by a shortage of neurons.
