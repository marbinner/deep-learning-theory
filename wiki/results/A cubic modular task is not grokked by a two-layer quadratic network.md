---
type: result
summary: On the modular task whose target is r³+rs²+s modulo P, a two-layer quadratic network trained on it never reaches a test accuracy above 1%, at a training fraction of 0.9 and above.
rigor: empirical
provenance: published
source: "[[gromov2023grokking]]"
locator: "Section 3.2 and Appendix C"
assumes: ["[[Modular arithmetic task (definition)]]", "[[Two-layer quadratic network (definition)]]", "[[Squared loss]]", "[[Standard normal initialization of a two-layer network]]"]
unreported: [algorithm, regime]
models: ["[[Modular arithmetic tasks]]"]
architectures: ["[[Multilayer perceptron]]"]
excludes: ["[[Grokking]]"]
review: draft
---

Train a [[Two-layer quadratic network (definition)|two-layer quadratic network]] on the [[Modular arithmetic task (definition)]] whose operation is

$$(r, s) \mapsto r^3 + r s^2 + s \bmod P ,$$

with the [[Squared loss|squared loss]] from the [[Standard normal initialization of a two-layer network|standard normal initialization]]. The paper does not report the optimizer or whether this run used any regularization. The test accuracy never rises above $1\%$, including at a training fraction of $0.9$ and above. The paper records this as an example of a modular function that is not grokked, and reports that it does not generalize for a transformer either.

> [!notation]
> - $r$, $s$ — the two residues that form an input pair.
> - $\alpha$ — the training fraction: the share of the $P^2$ pairs in the training set.

```quote
$f(n,m)=n^{3}+nm^{2}+m$. We do not have an analytic solution. The generalization never rises above $1\%$. [...] One particularly interesting example was found by [11], $f(n,m)=n^{3}+nm^{2}+m$, which does not generalize even for $\alpha>0.9$, both for transformer and MLP architectures.
```

## Method

The network and the encoding are those of the source's setup (Section 2): a two-layer quadratic network without biases in the mean-field parametrization, one-hot inputs of dimension $2P$, one-hot outputs of dimension $P$, the squared loss and the standard normal initialization. The learning curve of Figure 10 of the source is at $\alpha = 0.9$, and the text says the task does not generalize even for $\alpha > 0.9$; the appendix reports that its test accuracy never rises above $1\%$. The paper does not state the optimizer or the regularization of this run. The preactivation plots for the other modular functions in the same appendix say that they were found by AdamW, and Figure 10 reports only the learning curves. The paper reports the same failure for a transformer.

## Remarks

- The statement is an observation about this task, this architecture and this loss. The paper does not prove that no training procedure can learn the task, and it does not give a criterion that separates the modular functions that are grokked from those that are not; it says that this is not clear.
- The source's setup states the squared loss (Section 2), but it does not state whether this run added a penalty to it. The note therefore names the squared loss and does not claim that there is no regularization; the absence of a penalty is neither assumed nor asserted.
- The paper attributes the example to [[power2022grokking]], who report that it was memorized without generalizing at any training fraction up to $95\%$ for a transformer.
- The paper states that whether grokking happens depends on the modular function at hand, with the architecture and the optimizer fixed (Section 3.2).
