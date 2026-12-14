---
type: result
summary: At a fixed fine-tuning set, the performance of a pretrained Transformer keeps improving as the model grows, with a slope that is reduced rather than zero.
rigor: empirical
provenance: published
source: "[[hernandez2021scaling]]"
locator: "Abstract and Figure 3"
assumes: ["[[Pre-training on natural language and fine-tuning on Python code]]", "[[Token-level cross-entropy on Python code]]", "[[Fixed size of the in-domain data set]]", "[[Initialization from a pretrained language model]]", "[[Cross-entropy of the next token]]", "[[Adam]]"]
about: ["[[Scaling laws for transfer]]"]
architectures: ["[[Transformers]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

At a [[Fixed size of the in-domain data set|fixed size of the in-domain data set]], the performance of a Transformer pretrained on natural language and fine-tuned on Python keeps improving as the number of parameters grows: when the data limit the model, the slope of the scaling law is reduced rather than going to zero.

```quote
When we train increasingly large neural networks from-scratch on a fixed-size dataset, they eventually become data-limited and stop improving in performance (cross-entropy loss). When we do the same for models pre-trained on a large language dataset, the slope in performance gains is merely reduced rather than going to zero.
```

## Method

The models are the same Transformers as in [[Effective data transferred follows a power law in parameters and fine-tuning data]], trained to convergence at the optimal early-stopping point with [[Adam]]. The paper compares the pretrained runs with the from-scratch runs of the same sizes, each at a fixed size of the fine-tuning set (Figure 3).

## Remarks

- The paper's sentence compares the two curves; the statement above keeps the half of it that is about the pretrained model, because the from-scratch model does not meet the condition on the initialization.
- The figure's caption says that the from-scratch models are entirely data-constrained in the flat regions, and that the fine-tuned curves change slope rather than flattening (Figure 3).
- The paper fits the curves by dataset size with the functional form of a power law plus a constant (Figure 3), and the attempt to fit a global law to the from-scratch runs was too poor to serve as a foundation for a unified scaling law (Appendix E).
