---
type: result
summary: A transformer language model with no position embeddings and a fixed linear penalty on the distance between query and key, trained on 512 tokens, improves its perplexity up to about three times that length.
rigor: empirical
provenance: published
source: "[[press2022train]]"
locator: "Sections 3 and 4.1, Figures 4 and 5, Figure 6, Appendix Table 5"
assumes: ["[[Training on shorter sequences than the test sequences]]", "[[WikiText-103]]", "[[Autoregressive next-token objective]]"]
uses: ["[[Sinusoidal positional encoding]]"]
architectures: ["[[Transformers]]"]
shows: ["[[Length generalization (definition)]]"]
unreported: [algorithm, initialization]
review: draft
---

Replace the position embeddings of a transformer language model by a fixed penalty added to each attention score, proportional to the distance between the query and the key and with a slope that differs by head, and train it on [[WikiText-103]] with [[autoregressive next-token objective|next-token prediction]]. A model trained on subsequences of 512 tokens reaches a perplexity of 18.40 at a validation length of 3072 tokens, against 19.73 at 512, so it improves as the input grows to six times its training length; its perplexity keeps improving to at least around three times the training length, and the paper reports the $L=512$ model improving perplexity even when the validation length exceeds 12k tokens. A sinusoidal model of the same size and recipe degrades past its training length, as [[Sinusoidal positional encodings do not extrapolate to longer sequences]] reports. The source's name for the method is attention with linear biases (ALiBi) (Sections 3 and 4.1 of [[press2022train]]).

```quote
Our second observation is that all of our models can extrapolate, and they obtain improved perplexity scores when handling more tokens than they observed during training. For example, our model trained on 512 tokens (which achieves 19.73 perplexity when evaluating subsequences of length 512 in the development set) achieves a perplexity score of 18.40 on the development set when extrapolating to subsequences of length 3072.
```

## Method

The model is the transformer of Baevski and Auli with 16 layers of dimension 1024 and 8 heads, as in the sinusoidal baseline of the source, with the sinusoidal position embeddings removed and the linear bias added to the attention scores. The slopes are the geometric sequence from $1/2$ to $1/256$ over the eight heads, fixed before training. The model is trained on WikiText-103 for 205 epochs with no other change of hyperparameters. The paper also trains a 1.3-billion-parameter model with 25 layers of dimension 2048 and 16 heads on a 461 GB corpus of RoBERTa data and English CC-100, on sequences of 1024 tokens: it reaches a perplexity of 8.9 at 2024 tokens against 9.16 at 1024, and outperforms by 0.09 perplexity a sinusoidal model trained on 2048 tokens evaluated at the same length (Section 4.2, Figures 5 and 6).

## Remarks

- The improvement is largest around twice the training length in the 1.3B runs; beyond that the model maintains its perplexity rather than improving it, and the source says performance peaks at about twice the training length (Section 1).
- The source attributes much of the advantage to the model's avoidance of the early token curse: in a long subsequence, the predictions near its start have little context, and a model that extrapolates can be evaluated on longer subsequences with more context per prediction (Appendix B). That explanation is the source's analysis, not a separate result.
- This statement is about perplexity on natural text. [[kazemnejad2023impact]] report that ALiBi is not the best encoding on downstream reasoning tasks, and that its apparent length generalization on text can be reproduced by a window attention mask.
- The optimizer and the initialization are not reported in the paper, so both are listed as unreported.
