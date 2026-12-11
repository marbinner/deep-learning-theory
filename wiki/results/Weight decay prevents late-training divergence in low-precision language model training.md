---
type: result
summary: In a 124M-parameter GPT-2 model trained on OpenWebText in bfloat16 at learning rate 0.001, every run without weight decay diverges late in training and does not recover, while runs with weight decay train stably.
rigor: empirical
provenance: published
source: "[[dangelo2024why]]"
locator: "Section 3 and Figure 8"
assumes: ["[[AdamW]]", "[[Cross-entropy of the next token]]", "[[Next-token prediction on text]]", "[[Initialization with standard deviation 0.02]]", "[[OpenWebText]]"]
excludes: ["[[Training divergence]]"]
architectures: ["[[Transformers]]"]
review: draft
---

A GPT-2 model of 124M parameters is trained on OpenWebText with [[AdamW]] on the [[Cross-entropy of the next token|cross-entropy of the next token]], for 50,000 iterations at batch size 256, with the context length 1024, the learning rate 0.001 and a cosine decay of the learning rate by a factor of ten, in bfloat16 precision, and with gradient clipping at global norm one. Three random seeds are run for each setting. The source reports:

- Without weight decay, the three runs in bfloat16 diverge late in training, and the model does not recover after the loss spikes: the final training loss is worse than that of a run that stays stable.
- The same runs in float32 precision are entirely stable, and the runs in bfloat16 with weight decay 0.1 are stable.
- Lowering the learning rate from 0.001 to 0.0006 also prevents the divergence, but it trains more slowly and ends at a worse training loss; the source reports the higher learning rate together with weight decay as the better remedy.
- Every run uses gradient clipping at a global norm of one, and the runs still diverge; the source does not test clipping without it.

```quote
We observe that even more stable bfloat16 data type can still exhibit late-training spikes that irreparably harm model performance in standard practical settings, such as with a larger context length (e.g., $1024$ instead of $256$ as in the previous experiments). [...] Runs with a moderate LR $0.001$ (the default LR of Adam) without WD exhibit late-training divergence for all random seeds when using bfloat16. By comparison, training with float32 remains entirely stable. Importantly, we observe that the model does not recover after the loss spikes which contrasts with the loss spikes described in the Edge of Stability phenomenon (Cohen et al., 2021; Cohen et al., 2022). We emphasize that all these runs use gradient clipping with the standard $\ell_{2}$-threshold. Finally, we observe that divergences can be prevented by reducing the LR, e.g., from $0.001$ to $0.0006$. However, this adjustment leads to slower training, as illustrated in Fig. 24 in the Appendix. Instead, the most effective approach is to use a higher LR of $0.001$ with WD, which enables stable bfloat16 training and yields a better final training loss.
```

## Method

The model is the GPT-2 architecture of 124M parameters, in the NanoGPT implementation, trained on OpenWebText with AdamW at $\beta_1 = 0.9$ and $\beta_2 = 0.95$, a 400-iteration linear warm-up, a cosine decay of the learning rate by a factor of ten, weight decay 0.1 where it is used, and bfloat16 parameters, with three seeds per setting. The context length is 1024 in the runs that diverge; the source's other experiments use 256. The divergence is read off the training loss, and the paper reports the final loss and the weight norm of the runs.

## Remarks

- The statement is about one model, one corpus, one context length and one precision. The source says its experiments are at a smaller scale than the largest language models, and it does not report the same divergence for other architectures or other precisions.
- The paper does not identify the numerical mechanism by which bfloat16 turns a stable float32 run into a diverging one. It reports that the run does not recover, which separates this divergence from the fast spikes of the [[Edge of stability]], and that the divergence is avoided by a smaller learning rate or by weight decay.
- The learning rate, the batch size, the context length and the precision are the numbers of this experiment and not conditions of the statement: the source does not vary them one at a time across a range.
- The weight decay here is the decoupled decay of [[AdamW]], applied to the parameters directly and not added to the loss.
