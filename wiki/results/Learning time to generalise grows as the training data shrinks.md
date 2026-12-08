---
type: result
summary: On the permutation composition task, the number of steps needed to generalize rises steeply as the training set shrinks, while the number needed to fit the training set does not.
rigor: empirical
provenance: published
source: "[[power2022grokking]]"
locator: "Section 3.1.1 and Figure 1 (centre)"
about: ["[[Grokking]]"]
review: draft
---

For the composition of permutations in the group of five elements, the median number of optimization steps until validation accuracy first reaches 99% grows rapidly as the fraction of equations used for training falls. Near 25–30% of the data, a decrease of one percentage point in the training fraction increases that median by 40–50%. Over the same range the number of steps until training accuracy first reaches 99% stays between $10^3$ and $10^4$ and generally falls as the training set shrinks. The paper reports the same pattern for every operation on which the networks generalized.

## Method

The transformer and the optimizer are those of [[Grokking of transformers on binary operation tasks]], with a budget of $5 \cdot 10^5$ optimization steps. The results are aggregated over seven random seeds.

## Remarks

The result is about the time to reach a fixed accuracy, not about the final accuracy, which the paper reports stays at 100% over the range of training fractions where the networks generalize. The steep rise is reported as a way to trade computation for performance on less data; the paper does not give a mechanism for it.
