---
type: result
summary: Two-layer language models trained on 60 corpora with controlled repeats form an induction head only above a boundary in the frequency and reliability of repeated bigrams, and reliability counts more than twice as much as frequency.
rigor: empirical
provenance: published
source: "[[aoyama2026predicting]]"
locator: "Sections 7.2 and 7.3, Figure 5"
assumes: ["[[Semi-natural sequences with imposed frequency and reliability of repeated bigrams]]", "[[Two-layer GPT-2 with eight heads per layer]]", "[[Next-token prediction on a text corpus]]"]
unreported: [initialization, algorithm, objective]
uses: ["[[Frequency and reliability of repeated bigrams]]", "[[Prefix-matching score of an attention head]]"]
shows: "[[Induction heads]]"
architectures: ["[[Transformers]]"]
about: ["[[Birth of an induction head]]", "[[Induction heads]]"]
review: draft
---

Sixty language models with [[Two-layer GPT-2 with eight heads per layer|two layers]] are trained, each on [[Semi-natural sequences with imposed frequency and reliability of repeated bigrams|sequences]] with its own [[Frequency and reliability of repeated bigrams|frequency]] $p_{\mathrm{rep}}$ and reliability $p_{\mathrm{ind}}$ of repeated bigrams. The best [[Prefix-matching score of an attention head|prefix-matching score]] of the heads of a model at the end of training is fitted by

$$\mathrm{PM}\approx\frac{1}{1+\exp\bigl(-4.299\,(0.472\log p_{\mathrm{rep}}+1.251\log p_{\mathrm{ind}}+2.322)\bigr)}$$

with a mean squared error of 0.019. The score is one half on the curve $p_{\mathrm{ind}}=0.156\,p_{\mathrm{rep}}^{-0.378}$. Above it an induction head forms, and below it none does. The logarithm of the reliability has more than twice the weight of that of the frequency.

```quote
We can see that the best PS is more than twice as sensitive to reliability as it is to frequency, matching our earlier observation. Lastly, plugging in the fitted values and solving for $P_{B}$, we obtain a functional form: $P_{B}=0.156\times{P_{A}}^{-0.378}$.
```

```figure
id: induction-head-data-boundary
title: Where induction heads form, by the repeats in the data
about: The curves are level lines of the logistic function that the source fits to the final prefix-matching score of 60 two-layer language models, with its four fitted constants. The grey line is the level one half, which the source calls the decision boundary. The other line is the level set by the control. No data points are drawn.
x: frequency: share of tokens that occurred before | 0.01 .. 0.9 | log
y: reliability: probability that the same token follows | 0 .. 1
control: s | prefix-matching score | 0.1 .. 0.9 step 0.05 | 0.8
series: score one half | 0.156 * x^(-0.378) | grey
series: score set by the control | exp((ln(s/(1-s))/4.299 - 2.322 - 0.472*ln(x))/1.251)
```

## Method

Section 7. Frequency and reliability are set on a grid, with frequencies from 0.01 to 0.9 and reliabilities from 0.1 to 0.9, and one model is trained for each pair. The logistic function is then fitted to the best prefix-matching score of each model.

## Remarks

- **Whether, not when.** The result is about the end of training. The source does not relate the two statistics to the update at which the head appears in this experiment, and notes that its smaller vocabulary probably shifts that update (Section 3.2).
- Two corpora with the same number of completed repeats can differ in whether the head forms. With frequency 0.1 a head forms at every reliability above 0.2, while with reliability 0.1 it never does (Section 7.2).
- In a further experiment with fully synthetic data the source finds that no single property it varies is enough by itself, and that the shape of the token distribution and the presence of categories of tokens matter only near the boundary (Section 8). By other scores than this one, some models show partial induction where this score shows none (Appendix K).
- The spacing between a token and its repeat is not varied.
