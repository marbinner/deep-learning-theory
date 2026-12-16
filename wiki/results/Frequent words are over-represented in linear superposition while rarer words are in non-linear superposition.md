---
type: result
summary: In an m equals 800 ReLU autoencoder on WikiText bag-of-words data, a linear-superposition test classifies the 522 most frequent words as linear and 4073 words as non-linear superposition.
rigor: empirical
provenance: published
source: "[[prieto2026from]]"
locator: "Section 4, after Figure 5"
assumes: ["[[Squared reconstruction error of a tied-weight autoencoder]]", "[[Bag-of-words superposition data]]", "[[Tied-weight autoencoder]]"]
unreported: [target, initialization, algorithm]
shows: ["[[Linear superposition]]", "[[Non-linear superposition]]"]
quantity: ["[[Per-feature coefficient of determination]]"]
models: ["[[Toy model of superposition]]"]
review: draft
---

In a tied-weight ReLU autoencoder trained on [[Bag-of-words superposition data|WikiText bag-of-words data]] with bottleneck $m=800$, the source performs a linear-superposition test on the learned features using a threshold of $0.5$ on the reconstruction coefficient. The test classifies $4073$ words as represented in [[Non-linear superposition|non-linear superposition]] and the most frequent $522$ words as represented in [[Linear superposition|linear superposition]]. The source explains this heterogeneity by noting that word frequencies in natural text are heavy-tailed, so some features can exploit correlation structure with a linear decoder while others rely on stronger filtering or remain nearly orthogonal.

```quote
Word frequencies in natural text are highly heterogeneous (Zipf, 1949; Clauset et al., 2009), so different features need not be represented by the same mechanism. Some can exploit correlation structure and remain in linear superposition, while others are represented through stronger interference filtering or become nearly orthogonal. Performing a linear superposition test on the $m=800$ model used in Figure 9, and using $R=0.5$ as a threshold, we find that 4073 words are represented in non-linear superposition, while the most frequent 522 words are represented in linear superposition.
```

## Method

The source takes a tied-weight ReLU autoencoder at latent width $m=800$ trained on WikiText-BOWS and applies a linear decoder test for each word, classifying a word according to whether its linear recovery exceeds the threshold $0.5$. It reports $4073$ words in the non-linear class and the most frequent $522$ words in the linear class. The passage does not state the weight-decay setting, optimizer or initialization of the tested model. The source also compares two groups of words, the months and the first ten Roman numerals, and measures the off-diagonal Frobenius norms of their weight Gram matrices across latent widths (Figure 6), finding that the month structure disappears earlier than the Roman-numeral structure.

## Remarks

- The result is a count under a fixed threshold and width; the source does not report confidence intervals or a formal separation of frequencies in the two classes.
- The source offers frequency heterogeneity as an interpretation, and also shows in Figure 6 that groups with different covariance structure behave differently as width grows. It does not vary the distribution of word frequencies while holding the covariance fixed, so the experiment does not isolate the causal effect of frequency or higher-order statistics.
