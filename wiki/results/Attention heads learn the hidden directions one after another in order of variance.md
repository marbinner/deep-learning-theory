---
type: result
summary: After they separate, softmax attention heads on the token extraction task pick up the principal directions of the varying signal one at a time, the largest variance first; each softmax head ends on a mixture of them.
rigor: heuristic
provenance: published
source: "[[sagitova2026specialization]]"
locator: "Result III.1 and Lemma III.1, Figures 2 and 3"
assumes: ["[[Token extraction with hidden sequence-dependent directions]]", "[[Attention heads averaged with equal weight]]", "[[Independent Gaussian attention vectors with norm of order one]]", "[[Squared loss]]", "[[Fresh-batch SGD on attention heads with learning rate over batch size below one over the token dimension]]", "[[Token dimension tends to infinity at a fixed number of tokens and heads]]", "[[Small mean signal and small initial attention vectors]]"]
uses: ["[[Overlaps of attention heads with hidden directions]]", "[[SGD on averaged attention heads follows a closed gradient flow of their overlaps]]"]
shows: "[[Simplicity-to-complexity learning order]]"
models: ["[[Teacher-student setup]]"]
architectures: ["[[Transformers]]"]
about: ["[[Training dynamics of attention]]", "[[Specialization of attention heads]]", "[[Saddle-to-saddle dynamics]]"]
review: draft
---

In the setting of [[Attention heads separate after a time of order log d]], let the weights $a$ of the hidden directions have covariance matrix $\operatorname{Cov}(a)$. During and after the time at which the heads separate, they learn the eigenvectors of $\operatorname{Cov}(a)$ one after another, from the largest eigenvalue to the smallest, moving from saddle to saddle. Directions with equal variance are learned together. What a head ends on depends on the normalisation of its attention:

- with the softmax and the softmax-1, a head learns a mixture $\pm e_1\pm e_2\dots\pm e_F$ of the eigenvectors, and different heads take different signs;
- with the Bayes-softmax, heads tend to a single direction $\pm e_f$.

```quote
During and after $\tau^{\mathrm{s}}$, the specialization of the heads occurs in a sequential way, via a saddle-to-saddle dynamics, learning the eigenvectors $(e_{f})_{f\in[F]}$ of $\cov\theta$ from the largest eigenvalue to the smallest. Moreover, softmax and softmax-1 learn mixtures of $(e_{f})_{f}$.
```

> [!notation]
> - $a$ — the weights of the hidden directions in one sequence.
> - $F$ — the number of hidden directions.
> - $e_f$ — the $f$-th eigenvector of the covariance matrix of $a$, in order of decreasing eigenvalue. Upright $\mathrm e$ is the base of the logarithm.

## Derivation

Near the state of identical heads the loss is quadratic in the overlaps orthogonal to the mean signal. The source computes its Hessian: the directions of fastest descent make the heads differ and follow the eigenvector of $\operatorname{Cov}(a)$ with the largest eigenvalue (Lemma III.1). A second expansion says that a direction not yet learned grows orthogonally, in the space of the heads, to those already learned (Lemma A.11). The later stages rest on heuristic arguments about the landscape and on numerical integration of the [[SGD on averaged attention heads follows a closed gradient flow of their overlaps|closed flow]].

## Remarks

- The source shows the sequence for weights that are independent Gaussian variables of unequal variance, with up to eight heads and three directions (Figures 2 and 3).
- Heads need not split evenly at first. In the numerics a head that is on the wrong side of a direction can move across later, which the source calls an excursion, and the final split is even (Section III, Figure 2). No theorem covers this part.
- The complementary roles come from an average of heads that must agree with the label. This is one mechanism of specialization in one model, and the source reports that others find heads which each take one direction in in-context linear regression.
