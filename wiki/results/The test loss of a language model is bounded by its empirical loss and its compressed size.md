---
type: result
summary: With probability at least one minus the confidence, the expected risk of any hypothesis of a finite space with a prior not depending on the samples is at most its empirical risk plus a term in the length of its code and the confidence.
rigor: proved
kind: theorem
provenance: published
source: "[[lotfi2024languagemodels]]"
locator: "Theorem A.1 (Appendix A.1), with the boundedness of the loss from Theorem A.2"
assumes: ["[[Training set drawn independently from the data distribution]]", "[[Bounded loss on one example]]", "[[Finite hypothesis space with a prior independent of the samples]]"]
independent-of: [target, initialization, regime]
review: draft
---

Let $\ell$ be the loss on one sample $x$, taking values in an interval of length $\Delta$ (so the loss is [[Bounded loss on one example]] under this restriction), let $\mathcal{F}$ be a finite hypothesis space, and let $P$ be a prior on $\mathcal{F}$ that does not depend on the samples. Let the samples $x_1, \dots, x_n$ be drawn independently from the data distribution under [[Training set drawn independently from the data distribution]], let $\hat R(\hat f)$ be the empirical risk of $\hat f \in \mathcal{F}$ and $R(\hat f)$ its expected risk. Then, with probability at least $1 - \delta$ over the samples, for every hypothesis $\hat f \in \mathcal{F}$ — in particular for one chosen from the data —

$$R(\hat f) \le \hat R(\hat f) + \Delta \sqrt{\frac{\log \frac{1}{P(\hat f)} + \log \frac{1}{\delta}}{2n}} ,$$

where $\log \frac{1}{P(\hat f)} \le \mathrm{len}(\hat f) \log 2 + 2 \log \mathrm{len}(\hat f)$ and $\mathrm{len}(\hat f)$ is the number of bits of a pre-specified code that represents $\hat f$. The paper calls a bound vacuous when it does not beat the random-guess value of the loss — $\log_2 V$ for bits per dimension — and reports that its measured bounds for the compressed models stay below that value (Table 1); no condition on the code length makes the theorem itself non-vacuous. In the source the risk is the [[Bits per dimension]] loss of a document, made bounded by prediction smoothing (Theorem A.2, which fixes $\Delta = \log_2(1 + (1-\alpha)V/\alpha)$), and the samples are whole documents; the bound also holds when the empirical risk is evaluated on a subsample of the training set, at the price of two terms. The paper states that, in contrast with PAC-Bayes bounds, this finite-hypothesis bound applies to deterministically trained models.

> [!notation]
> - $\hat f$ — a hypothesis: one model of the finite hypothesis space, the function it computes.
> - $\delta$ — the confidence: the bound holds with probability at least $1 - \delta$.
> - $\Delta$ — the worst-case interval size: the length of the interval in which the loss of one sample takes its values.
> - $\alpha$ — the mixing weight of prediction smoothing: the probability mass put on the uniform distribution over the vocabulary at every token.
> - $V$ — the size of the vocabulary of the language model: the number of tokens the model's probabilities range over.
> - $\mathrm{len}(\hat f)$ — the number of bits of a pre-specified code that represents the hypothesis $\hat f$: its compressed description length, counted in bits.
> - $P(\hat f)$ — a prior: the prior probability of the hypothesis $\hat f$, its likelihood before the data is seen, a number in $[0, 1]$.
> - $A$ — the architecture: the fixed set of layers and connections of the model, given before the data is seen.

```quote
Consider a bounded risk $R(h,x_{i})\in[a,a+\Delta]$ and a finite hypothesis space $h\in\mathcal{H}$ for which we have a prior $P(h)$ that does not depend on $\{x_{i}\}$. Let the empirical risk $\hat{R}(h)=\frac{1}{m}\sum_{i=1}^{m}R(h,x_{i})$ be a sum over independent random variables $R(h,x_{i})$ for a fixed hypothesis $h$. Let $R(h)=\mathbb{E}[\hat{R}(h)]$ be the expected risk. [...] Therefore we conclude that for any $h$ (dependent on $x$ or not), with probability at least $1-\delta$, $\displaystyle R(h)\leq\hat{R}(h)+\Delta\sqrt{\frac{\log 1/P(h)+\log 1/\delta}{2m}}.$
```

```figure
id: language-model-bound-complexity-term
title: The complexity term of the bound against the compressed size of the model, in bits, for the empirical risk and vocabulary size that the controls set
about: The bound of Theorem A.1 of Lotfi, Finzi, Kuang, Rudner, Goldblum and Wilson, "Non-Vacuous Generalization Bounds for Large Language Models" (ICML 2024), equation (5) of Appendix A.1, in the symbols of the statement: the bound on the expected risk is the empirical risk plus the complexity term Delta times the square root of (log 1/P + log 1/delta) divided by twice the sample size, and the source bounds log 1/P by len log 2 plus two times log len. The curve is the complexity term Delta sqrt((len log 2 + 2 ln len + log 1/delta)/(2n)), in bits per dimension, against the compressed size len in bits, for the smoothing Delta that the vocabulary control fixes through the mixing weight alpha of Theorem A.2 and for the confidence delta and the sample size n of the controls; the horizontal line is the random-guess value log2 V of the bits-per-dimension loss that the source measures its bounds against, and the curve crosses it near len = 1.7e4, where the bound stops beating random guess. It is the formula of the theorem, not a measurement: nothing here is simulated.
x: compressed size len (bits) | 1 .. 10000000 | log
y: complexity term (bits per dimension) | 0.01 .. 1000 | log
control: alpha | mixing weight alpha | 0.01, 0.05, 0.1, 0.2, 0.5 | 0.05
control: v | vocabulary size V | 1000, 10000, 50257 | 10000
control: delta | confidence delta (log10) | -4, -3, -2, -1 | -3
control: n | documents in the sample n (log10) | 3, 4, 5, 6 | 4
let: delta_range = ln(1 + (1 - alpha) * v / alpha) / ln(2)
series: complexity term | delta_range * sqrt((x * ln(2) + 2 * ln(x) + ln(1 / 10^delta)) / (2 * 10^n))
series: random guess, log2 V | ln(v) / ln(2) | grey
```

## Proof

The source proves it in Appendix A.1, Theorem A.1: Hoeffding's inequality for a fixed hypothesis, then a union bound weighted by the prior over all hypotheses of the finite space, which covers a hypothesis chosen from the data. The boundedness of the risk is the content of Theorem A.2 of the same appendix: prediction smoothing of an autoregressive language model puts the bits-per-dimension loss of a document in an interval of size $\Delta = \log_2(1 + (1-\alpha)V/\alpha)$.

## Remarks

- The prior is the Solomonoff-type prior $P(\hat f) \le 2^{-K(\hat f \mid A)}$ of the source, where $K(\hat f \mid A)$ is the prefix Kolmogorov complexity of $\hat f$ given the architecture $A$; the source replaces $\log \frac{1}{P(\hat f)}$ by the computable $\mathrm{len}(\hat f) \log 2 + 2 \log \mathrm{len}(\hat f)$.
- The statement above is written for the document-level bound of the source. The source also gives a sequence-level version (Appendix B), where the samples are non-overlapping chunks of the concatenated corpus; its interpretation of the randomness shifts from the sampling of documents to the sampling of sequences, and the values are very close to the document-level ones.
- A subsample of the training set may replace the full one in the empirical risk: the source derives a version with two terms, one in $1/\sqrt{m}$ over the full set and one in $1/\sqrt{n}$ over the subsample, and evaluates the empirical risk on $n = 10{,}000$ documents.
- The bound holds for the hypothesis whose code length is plugged in, whatever algorithm produced it; the compression that makes $\mathrm{len}(\hat f)$ small is chosen during training ([[SubLoRA]] in the source), so the bound is a statement about the compressed model, not about the uncompressed one.
- The source writes the hypothesis as code `h`, the sample size as `m` and the hypothesis space as code `\mathcal{H}`; here the hypothesis is $\hat f$, the sample size is $n$, the wiki's notation, and the hypothesis space is $\mathcal{F}$, except in the subsampled version, where $n$ is the subsample size as in the source, and in the quote, which keeps the source's own symbols.