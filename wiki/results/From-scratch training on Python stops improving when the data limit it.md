---
type: result
summary: For a Transformer trained from scratch on Python, at a fixed training set, the test loss stops falling as the model grows once the data limit it.
rigor: empirical
provenance: published
source: "[[hernandez2021scaling]]"
locator: "Figure 3"
assumes: ["[[From-scratch training on Python code]]", "[[Token-level cross-entropy on Python code]]", "[[Fixed size of the in-domain data set]]", "[[Cross-entropy of the next token]]", "[[Adam]]"]
unreported: [initialization]
about: ["[[Scaling laws for transfer]]"]
architectures: ["[[Transformers]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

For a Transformer trained from scratch on Python, at a [[Fixed size of the in-domain data set|fixed size of the training set]] that is small enough to limit it, the test loss does not fall as the number of parameters grows: over large regions the curve is flat, and the model gets no benefit from more parameters.

```quote
We observe large flat regions where the from-scratch models are entirely data constrained (purple and blue lines) and get no benefit from increased parameters, whereas the fine-tuned scaling laws display only a change in slope when they are data-limited (green lines).
```

## Method

The models are Transformers spanning four orders of magnitude in the number of non-embedding parameters, trained on fractions of the 22-billion-character Python corpus, and Figure 3 holds the size of the training set fixed along each curve as the number of parameters varies. The same runs are plotted against the size of the training set in Figure 5, where the smallest from-scratch models are seen to perform better than the fine-tuned models at the largest datasets.

## Remarks

- The paper's caption attributes the flat regions to the model's being entirely data-constrained; it does not say that a larger model could not improve if it were trained on more data.
- The paper does not report how the from-scratch weights were initialized, so this note lists the initialization as unreported.
- The paper says that its fit of a closed form to the from-scratch Python runs was not good enough to serve as a foundation for a unified law (Appendix E).
