---
type: assumption
summary: Every token marginal has full support on the unit cube, and the joint distribution of any prefix has non-empty regular closed support.
axis: data
source: "[[ahuja2024provable]]"
locator: "Assumption 2 and Theorem 4"
review: draft
---

The sequence data of [[ahuja2024provable]] have **full token support and regular closed joint support** when each token is supported on the whole unit cube in its token space, and the joint support of every prefix of the sequence is non-empty and regular closed — equal to the closure of its interior — up to the maximum training length. Individual tokens can occur anywhere in the cube, while the combinations seen in training can be a much smaller subset of the product cube.

```quote
In most of our results in the main body, we invoke Assumption 2. [...] #### Theorem 4 . If $\mathcal{H}$ follows Assumption 1, the realizability condition holds, i.e., $f\in\mathcal{H}$, $\mathsf{supp}(X_{j})=[0,1]^{n},\;\forall j\geq 1$, and the regular closedness condition in Assumption 2 holds, then the model trained to minimize the risk in (1) with $\ell_{2}$ loss generalizes to all sequences in the hypercube $[0,1]^{nt},\;\forall t\geq 1$ and thus achieves length and compositional generalization.
```

## Remarks

- The quote combines the source's Assumption 2, which says that the joint support of every sequence prefix up to the maximum training length is non-empty and regular closed, with the statement of Theorem 4, which adds full marginal token support on the unit cube; the omitted passage states the assumptions used in the paper's results.
- The source notes that the regular closedness assumption is satisfied for many continuous token distributions but not for discrete tokens, for which it provides extensions in its appendix (Theorem 17).
