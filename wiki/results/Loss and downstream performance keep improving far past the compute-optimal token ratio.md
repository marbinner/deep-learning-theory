---
type: result
summary: For language models trained far past compute-optimality, the loss keeps falling and the average downstream score keeps improving as the tokens per parameter grow to 10,000, with no evidence of a saturation point in the range tested.
rigor: empirical
provenance: published
source: "[[sardana2024beyond]]"
locator: "Section 4, Figure 3"
assumes: ["[[Next-token prediction on text]]", "[[Cross-entropy of the next token]]", "[[Lion]]"]
uses: ["[[Token multiplier]]"]
architectures: ["[[Transformers]]"]
unreported: [initialization]
about: ["[[Overtraining small models]]"]
review: draft
---

For transformer language models of 150 million to 6 billion parameters trained on a single epoch over a corpus of general web text and code, the loss keeps falling and the average of the normalized downstream accuracies keeps rising as the [[Token multiplier|token multiplier]] grows from 10 to 10,000, with no evidence of a saturation point in the range tested: the loss of the 150-million-parameter model does not flat-line up to $10{,}000$ tokens per parameter, and the larger models, tested up to 1,000, show none either. The paper reads this against a claimed critical model size, below which no amount of data could match the quality of a Chinchilla-style model.

```quote
In Figure 3, we show the major results of our experiments. Our key finding is that loss continues to decrease as we increase tokens per parameter, even to extreme ratios. Although it takes exponentially more tokens to reduce loss at large ratios, loss does not plateau as we scale to 10,000 tokens per parameter for our 150M model. [...] We also show results for downstream metrics. Fig. 3(b) shows that the Gauntlet Average improves as we increase tokens per parameter — again, we find no evidence of a “saturation” point, beyond which additional tokens do not result in better performance.
```

## Method

Forty-seven MPT-architecture transformer language models, from 151 million to 6.05 billion parameters, are trained on trillions of tokens of general web text and code for a single epoch with no repetition, at token-per-parameter ratios from 10 to 10,000; the largest ratios are reached only by the smallest models because of compute limits (Appendix C, Table 4). All models use ALiBi, grouped-query attention, the Lion optimizer with weight decay equal to the learning rate, cosine warm-up of a duration equal to three times the number of model parameters, and norm gradient clipping with threshold 1; the maximum sequence length is 4096 tokens, and the learning rate and batch size vary with model size (Appendix C). The downstream score is the Gauntlet Average, the accuracy over the tasks of a version of the Evaluation Gauntlet in five categories, each task weighted equally after subtracting its baseline accuracy and normalizing (Section 3).

## Remarks

- The source finds no evidence of a saturation point up to 10,000 tokens per parameter for the 150M model and up to 1,000 for the larger ones, and says that further experiments are needed beyond that (Section 4).
- The loss versus compute curves grouped by token-per-parameter ratio are nearly parallel for ratios of 20 and above, so models learn at similar efficiency per FLOP whether training is near compute-optimal or far past it; training below 20 tokens per parameter is less efficient, in line with the Chinchilla paper (Section 4, Figure 4).
- Downstream accuracy improves as the loss falls, and the correlation tightens as the loss falls: at low loss, smaller decreases in loss bring larger improvements in downstream accuracy (Section 4, Figure 3).
- The source's models are of one architecture, MPT (Section 4), and the paper names two limits of its range: further work is needed to show whether the result scales beyond 10,000 tokens per parameter or at larger model sizes, and the testbed does not reach the scale of the Chinchilla paper — 6B against 16B parameters, 47 runs against 400 (Sections 4 and 8). The paper does not test other architectures and does not state this as a limit of the result.
- The source's claim is about the range it trained; it explicitly leaves open what happens beyond 10,000 tokens per parameter and at larger model sizes (Section 8).