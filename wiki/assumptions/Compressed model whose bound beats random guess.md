---
type: assumption
summary: The compressed description of the trained model is short enough that the complexity term of the bound leaves the bound below the random-guess value of the loss.
title: Compressed model whose bound beats random guess
aliases: [Compressed description shorter than the training set]
axis: algorithm
source: "[[lotfi2024languagemodels]]"
locator: "Section 1 and Section 4.1"
review: draft
---

The number of bits of a pre-specified code that represents the trained model, $\mathrm{len}(\hat f)$, is small enough that the complexity term $\Delta \sqrt{(\log \frac{1}{P(\hat f)} + \log \frac{1}{\delta})/(2n)}$ of the finite-hypothesis compression bound of [[lotfi2024languagemodels]] — which is proportional to $\sqrt{\mathrm{len}(\hat f)/n}$ — leaves the empirical risk plus the complexity term below the random-guess value of the loss. The paper uses "vacuous" of a bound that does not beat the random-guess performance, which is $\log_2 V$ for [[Bits per dimension]] and $1 - 1/V$ for [[Top-k token error]] with $k=1$; non-vacuity is the empirical fact the paper reports for its models, measured against those values. The condition is a property of how the model is found, not of the data: [[lotfi2022compression]] and [[lotfi2024languagemodels]] find models whose description length makes the bound non-vacuous by training in a low-dimensional subspace and quantizing, and [[lotfi2024languagemodels]] reports that an uncompressed model of the same architecture, which has the best validation performance, gives vacuous bounds because of its large number of parameters.

```quote
The term vacuous refers to the random guess performance which is $\log_{2}V$ for BPD and $1-1/V$ for Top-1 Error, where $V$ is the vocabulary size. In contrast, we see that only using LoRA achieves vacuous bounds for Top-1 Error and only using subspace achieves a high value of empirical BPD.
```

> [!notation]
> - $\mathrm{len}(\hat f)$ — the number of bits of a pre-specified code that represents the hypothesis $\hat f$: its compressed description length, counted in bits.
> - $\delta$ — the confidence: the bound holds with probability at least $1 - \delta$.
> - $V$ — the size of the vocabulary of the language model: the number of tokens the model's probabilities range over.
> - $\Delta$ — the worst-case interval size: the length of the interval in which the loss of one sample takes its values.
> - $P$ — a prior: the prior probability of the hypothesis, its likelihood before the data is seen, a number in $[0, 1]$.

## Remarks

- The condition is stated for the compression bounds of the two Lotfi papers, where the complexity term of the bound is the compressed size of the model in bits; a bound whose complexity term is not a code length is not covered by it.
- It is a condition on the algorithm that finds the model: the same architecture and the same data can satisfy it or not, depending on whether training is restricted to a compressible parameterization. [[lotfi2024languagemodels]] report that quantization and arithmetic coding alone, without the subspace and low-rank structure imposed during training, leave the bounds vacuous.
- The paper does not prove that a model satisfying it generalizes better on every task, nor that compressibility is necessary for generalization; it computes bounds for the models that satisfy it and reports the bounds that the models which do not satisfy it fail to give.
- The source states no closed-form threshold on the code length (such as a comparison with the sample size) under which the bound is non-vacuous; the assumption above is the condition the paper's own measurements realize, and the wiki states it as the property that makes the bound non-vacuous rather than as a theorem of the source.
