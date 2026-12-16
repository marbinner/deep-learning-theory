---
type: result
summary: A limited-capacity deep set trained by expected risk minimization with full marginal token support and regular closed joint support generalizes to all sequences in the product cube at every length.
rigor: proved
kind: theorem
provenance: published
source: "[[ahuja2024provable]]"
locator: "Theorem 4"
assumes: ["[[Full token support and regular closed joint support]]"]
independent-of: [initialization, algorithm]
shows: ["[[Compositional generalization (definition)]]"]
uses: []
models: []
architectures: []
about: ["[[Compositional generalization]]"]
review: draft
---

Consider a hypothesis class of deep sets of limited capacity: every function in the class has the form of a single-hidden-layer perceptron applied to a sum of differentiable token embeddings, with a continuously differentiable bijective activation. If the target is realizable in this class, each token is supported on the whole unit cube in its token space, and the joint distribution of every training prefix has non-empty regular closed support, then any model minimizing the expected squared risk up to the maximum training length generalizes to all sequences in the product cube at every length. The proof shows that the learned token representation is a linear transform of the true one, which yields both length and compositional generalization. The paper extends the guarantees to transformers, state-space models and recurrent networks under their structural assumptions.

```quote
If $\mathcal{H}$ follows Assumption 1, the realizability condition holds, i.e., $f\in\mathcal{H}$, $\mathsf{supp}(X_{j})=[0,1]^{n},\;\forall j\geq 1$, and the regular closedness condition in Assumption 2 holds, then the model trained to minimize the risk in (1) with $\ell_{2}$ loss generalizes to all sequences in the hypercube $[0,1]^{nt},\;\forall t\geq 1$ and thus achieves length and compositional generalization.
```

## Proof

Proved in Section 4 and Appendix A of [[ahuja2024provable]]: agreement of the learned and true functions on the regular closed support of the training sequences implies equality of their derivatives and hence linear identification of the token representation, which extends to the product cube.

## Remarks

- The result assumes infinite data from the training distribution and realizability of the target; the source states that the regular closedness condition does not hold for discrete tokens and provides extensions in Appendix Theorem 17.
- High-capacity deep sets do not inherit the guarantee: the source constructs a permutation-invariant function that matches the target on training sequences and differs elsewhere, and reports that chain-of-thought supervision can restore length generalization in higher-capacity models.
