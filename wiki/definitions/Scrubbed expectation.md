---
type: definition
kind: quantity
summary: "The expectation of the behaviour being explained over samples of the causal scrubbing algorithm: the loss the model keeps when every activation is replaced as the hypothesis permits."
source: "[[Chan et al. 2022]]"
locator: "Section 3.2, The causal scrubbing algorithm"
review: draft
---

The **scrubbed expectation** of a [[Causal scrubbing hypothesis]] $h = (G, \mathcal{I}, c)$ on a dataset $D$ is

$$E_{\mathrm{scrubbed}}(h, D) = \mathbb{E}\, f(x_{\mathrm{scrubbed}}),$$

the expectation of the behaviour $f$ over the inputs that the scrubbing algorithm produces: for each of a number of sampled data points $x$, the algorithm runs the model recursively from the output node of $\mathcal{I}$ downwards, replacing, at every node, the activation of each important parent by the scrubbed activation of the corresponding node on a new datum that agrees with the reference datum on that node of $\mathcal{I}$, and the activation of each unimportant parent by its value on one shared randomly sampled datum. If the hypothesis is (reasonably) accurate, the source says, the replacements should not alter the loss, so the scrubbed expectation is close to $\mathbb{E}_{x \sim D} f(x)$; the post proposes the difference between the scrubbed expectation and the model's own expectation as a reasonable proxy for the faithfulness of the hypothesis.

```quote
We define the ***scrubbed expectation***, $E_\text{scrubbed}(h, D)$, as the expectation of the behavior $f$ over samples from this algorithm.
```

> [!notation]
> - $E_{\mathrm{scrubbed}}$ — the scrubbed expectation: the expectation of $f$ over the inputs the scrubbing algorithm samples. The source writes it `E_scrubbed(h, D)`.
> - $x_{\mathrm{scrubbed}}$ — an input produced by the scrubbing algorithm: the model run on activations resampled as the hypothesis permits.

## Remarks

- The appendix post gives the algorithm's distribution a name and two properties: the distribution $\tilde{D}$ of the $n$ inputs the algorithm assigns to the nodes of the treeified interpretation, the joint distribution of scrubbed inputs to every node equals the product distribution of the $f$-consistent inputs (Lemma 1), and the joint distribution of the top-level scrubbed inputs is the maximum-entropy distribution on $\mathcal{X}^n$ subject to that constraint (Theorem 2).
- Comparing $E_{\mathrm{scrubbed}}$ with $\mathbb{E}_{x \sim D} f(x)$ through the loss turns the comparison into the [[Percentage of loss recovered]], which normalizes it between the model's own loss and a randomized baseline.