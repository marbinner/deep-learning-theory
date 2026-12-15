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

For the composition of permutations in the group of five elements, the median number of optimization steps until validation accuracy first reaches 99% grows rapidly as the fraction of equations used for training falls. Near 25–30% of the data, a decrease of one percentage point in the training fraction increases that median by 40–50%. The number of steps until training accuracy first reaches 99% stays between $10^3$ and $10^4$ and generally falls as the training set shrinks. The paper reports a similar pattern of exponential increase for every operation on which the networks generalized.

```quote
In our setting, we observe a different phenomenon: while the converged performance stays constant at 100% within a range of training dataset sizes, the optimization time required to achieve that performance grows quicky as the dataset size is decreased. [...] In the vicinity of 25-30% of data, a decrease of 1% of training data leads to an increase of 40-50% in median time to generalization. While the number of steps until validation accuracy $>$ 99% grows quickly as dataset size decreases, the number of steps until the train accuracy first reaches 99% generally trends down as dataset size decreases and stays in the range of $10^{3}$-$10^{4}$ optimization steps. We’ve observed a similar pattern of exponential increase in optimization time until reaching generalization as dataset size decreases on all the algorithmic tasks for which we could get the networks to generalize.
```

## Method

The transformer is that described in [[Grokking of transformers on binary operation tasks]], with a budget of $5 \cdot 10^5$ optimization steps; the paper does not state which optimizer these runs used. The results are aggregated over seven random seeds.

## Remarks

The result is about the time to reach a fixed accuracy, not about the final accuracy, which the paper reports stays at 100% over the range of training fractions where the networks generalize. The steep rise is reported as a way to trade computation for performance on less data; the paper does not give a mechanism for it.
