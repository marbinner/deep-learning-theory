---
type: result
summary: In the two-layer attention-only model analysed, the induction heads have positive query-key and output-value eigenvalues, the source's summary statistic for matching and copying, and lie at the extreme positive corner of that plane.
rigor: empirical
provenance: published
source: "[[elhage2021mathematical]]"
locator: "Checking the Mechanistic Theory"
assumes: ["[[Attention-only transformer]]", "[[Next-token prediction on text]]", "[[Training data of Kaplan et al]]"]
uses: ["[[Query-key circuit]]", "[[Output-value circuit]]", "[[Attention-head composition]]"]
unreported: [initialization, objective, algorithm]
about: "[[Transformer circuits framework]]"
architectures: ["[[Transformers]]"]
review: draft
---

In the two-layer attention-only model that the source analyses, the heads it identifies as induction heads lie in the extreme corner of the plane whose axes are the positivity of the query-key and output-value eigenvalues. Their circuits have positive eigenvalues, the source's summary statistic for copying and matching, and their query-key circuits read the previous-token head's output through key composition. The source calls positive eigenvalues strong evidence of copying, not a proof, and reads the position of the induction heads as the signature that the construction of [[Two-layer attention-only transformers implement induction heads by composition]] predicts.

```quote
Although we're not confident that the eigenvalue summary statistic from the Detecting Copying section is the best possible summary statistic for detecting "copying" or "matching" matrices, we've chosen to use it as a working formalization. If we think of our attention heads as points in a 2D space of QK and OV eigenvalue positivity, all the induction heads turn out to be in an extreme right hand corner.
```

## Method

Empirical. The model is a two-layer decoder-only attention-only transformer with 12 heads of 64 dimensions, a context of 2048 tokens and dense attention, trained on the text dataset that the source names in its Technical Details (Model Details). The source identifies the induction heads from their attention patterns and their key composition with the previous-token head (Analyzing a Two-Layer Model), measures for each head the positivity of the eigenvalues of its query-key and output-value matrices, and plots the heads in the plane of the two measures (Detecting Copying Behavior; Checking the Mechanistic Theory). The finding is of this one model.

## Remarks

- The eigenvalue statistic is a summary, not a definition. The source says that a matrix can have all positive eigenvalues and still decrease the logit of a token, so positive eigenvalues are evidence of copying rather than a proof of it, and it reports no effect size.
- The model's optimizer and initialization are not reported, and its training data are reported only by reference to the dataset of Kaplan et al.; the source does not give a second model for comparison.