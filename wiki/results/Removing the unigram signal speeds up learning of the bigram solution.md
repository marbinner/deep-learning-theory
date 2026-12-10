---
type: result
summary: "Training transformers on Markov chain distributions with little or no unigram signal removes the long plateau and speeds up learning of the bigram solution, even when they are evaluated on the original distribution."
rigor: empirical
provenance: published
source: "[[edelman2024evolution]]"
locator: "Section 3.1, Figure 4(a) and Appendix B"
assumes: ["[[Markov chain sequence data (definition)]]", "[[Cross-entropy loss]]", "[[AdamW]]"]
shows: ["[[In-context bigram prediction (definition)]]"]
about: ["[[In-context learning]]"]
models: ["[[Markov chain sequence data]]"]
architectures: ["[[Transformers]]"]
unreported: [initialization]
review: draft
---

Consider a family of distributions over two-state Markov chains that interpolates between the distribution where the unigram strategy is Bayes optimal and the distribution where it is no better than uniform. The source builds the family in Appendix B: a parameter runs from 0 to 1; for each value it draws a number uniformly on the unit interval, shifts it towards its mirror image by an amount set by the parameter, draws a second number uniformly from a window around the shifted value and clips it to the unit interval; the two numbers, in random order, set the two rows of a two-state transition matrix. At the lower end the two rows nearly coincide, so the chain is nearly independent and the unigram strategy is nearly Bayes optimal; at the upper end the rows are nearly mirror images and the stationary distribution is nearly uniform, so the unigram signal is nearly absent (Section 3.1 and Appendix B). Transformers trained on a distribution with little or no unigram signal learn the bigram solution faster and spend less time on the unigram plateau than transformers trained on the original distribution, and the comparison is made on the original distribution.

```quote
To answer these questions, we define distributions over Markov chains that are in between the distribution where unigrams is Bayes optimal, and the distribution where unigrams is as good as uniform. As we see in Figure 4(a), the transformers that are being trained on the distribution where there is no unigrams “signal" train much faster.
```

## Method

Empirical. The transformer and the training setup are those of [[Transformers learn in-context Markov chain statistics in stages]]: two attention-only layers, hidden dimension $16$, sequence length $100$, AdamW with learning rate $3\times 10^{-5}$ and batch size $64$, with $k=2$ states (Appendix B). Figure 4(a) varies the data distribution over two-state chains and evaluates every model on the original distribution. The construction in Appendix B is described in the statement: the lower end of the parameter gives two nearly equal rows, a nearly independent chain and a nearly Bayes-optimal unigram strategy, and the upper end gives two nearly mirrored rows, a nearly uniform stationary distribution and almost no unigram signal.

## Remarks

- The result is an observation, and the source offers it as evidence that the unigram solution delays the bigram solution.
- The source's gradient calculation for the minimal model at the no-unigram end (Corollary A.2) shows that the leading preference of the positional embedding for the first coordinate disappears.
- The construction of the interpolating family is specific to two-state chains; the source says so and uses $k=2$ for this experiment.
- The caption of Figure 4(a) labels $0$ as the uninformative-unigram end and $1$ as the Bayes-optimal-unigram end, the other way round from the construction in Appendix B, where the lower end has nearly equal rows and the higher end has a uniform stationary distribution. This note follows the construction.