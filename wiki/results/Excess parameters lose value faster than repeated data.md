---
type: result
summary: In the fitted data-constrained law the value of excess parameters decays faster than the value of repeated tokens, so additional compute should go to more epochs rather than to a larger model.
rigor: empirical
provenance: published
source: "[[muennighoff2023scaling]]"
locator: "Section 5, Appendix A.1 and Appendix G"
assumes: ["[[C4]]", "[[Next-token prediction on text]]", "[[Cross-entropy of the next token]]", "[[Adam with a cosine learning rate schedule]]"]
architectures: ["[[Transformers]]"]
unreported: ["initialization"]
about: ["[[Data-constrained scaling laws]]"]
review: draft
---

The fit of [[Data-constrained scaling law]] gives a half-life of about 5.3 repetitions for excess parameters and of about 15.4 for repeated data, so a parameter added beyond the count that the data can support is worth less than a fresh token of equal computational cost. The consequence that the paper draws is that with a fixed compute budget and a fixed budget of unique tokens, epochs should be scaled faster than parameters, both still growing, in contrast to the equal scaling of parameters and data that [[Compute-optimal allocation scales parameters and data equally]] reports, whose fit assumes models are trained for a single epoch only. The paper checks this at $9.3 \times 10^{21}$ FLOPs: the model that its data-constrained frontier recommends, with 25 billion unique tokens and 27 per cent fewer parameters than the allocation of [[hoffmann2022training]], has better loss and downstream performance than that allocation.

```quote
As data is repeated for more than a single epoch, our fit predicts that excess parameters decay faster in value than repeated data ($R_{N}^{*}<R_{D}^{*}$). As a result, the data-constrained efficient frontier suggests allocating most additional compute to more epochs rather than more parameters. [...] However, note that they do not repeat the entire training data and their parametric fit explicitly relies on the assumption that models are trained for a single epoch only. Thus, there is no guarantee that their scaling predictions hold for repeated data. [...] We confirm this at scale by training the data-constrained compute-optimal model for $9.3\times 10^{21}$ FLOPs and 25 billion unique tokens as suggested by our efficient frontier. Despite having 27% fewer parameters, this model achieves better loss and downstream performance than the model suggested by the Chinchilla scaling laws (Figure 1 (right) and Table 8).
```

## Method

The two half-lives are the fitted values of Appendix A (Table 1), about $5.3$ repetitions for the parameters and $15.4$ for the data, obtained as described in the Method of [[Data-constrained scaling law]]. The comparison at $9.3 \times 10^{21}$ FLOPs is Figure 1 (right) and Table 8: the data-constrained frontier is read at the unique data budget of 25 billion tokens and the model it gives is trained and evaluated against the 8.7-billion-parameter, 178-billion-token allocation of [[hoffmann2022training]] at the same compute.

## Remarks

- The paper also reads the decision of the [[Galactica]] models to train 120 billion parameters on 450 billion tokens of a 106-billion-token corpus against its frontier, and finds that its law would have preferred about 40 billion parameters for 1.35 trillion tokens; it notes that the law is fitted on C4 and that the Galactica corpus is not C4 (Appendix G).
- The fitted half-lives come from a fit in which the runs where excess parameters or epochs raise the loss were removed, so the statement that excess parameters lose their value is about the decay of their value, not a claim that they never hurt.
- The argument in Appendix A.1 is that the two half-lives are ordered because the effective parameter count is reached first as compute grows; from that point on an added parameter is worth less than an added token of the same cost, and the optimal allocation departs from the proportional scaling of the Chinchilla law.
