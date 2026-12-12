---
type: result
summary: A looped Gemma 1B beats a reduced-size Gemma pretrained from scratch by up to 13.5 points of few-shot accuracy, and a rank-512 relaxed variant matches the full-size Gemma 2B uptrained on 60 billion tokens.
rigor: empirical
provenance: published
source: "[[bae2025]]"
locator: "Sections 3.2, 3.3, 3.4 and 3.6; Appendices F and I"
assumes: ["[[Gemma 2B]]", "[[Uptraining on SlimPajama]]", "[[Stepwise or average initialization of looped layers]]", "[[Seven few-shot language-modeling tasks]]", "[[Autoregressive next-token objective]]", "[[Forward Kullback-Leibler distillation from the full-size model]]", "[[AdamW]]"]
architectures: ["[[Transformers]]"]
unreported: []
about: ["[[Looped transformers]]"]
review: draft
---

Convert a pretrained transformer into a looped transformer that keeps one block of unique layers and repeats it, initialized from the pretrained weights and uptrained on a smaller corpus, and measure its few-shot accuracy against a non-recursive reduced-size model of the same parameter count, pretrained from scratch: the recursive Gemma 1B, two blocks of nine layers, outperformed the reduced-size baselines with equivalent parameter counts by up to 13.5 percentage points of average few-shot accuracy (51.7% versus 38.2%), and beat the full-size TinyLlama 1.1B and Pythia 1B ([[bae2025]], Section 3.4). A Relaxed Recursive Transformer, with depth-wise low-rank adaptation modules added to the tied block, reaches accuracy on par with the full-size model: the relaxed Gemma with rank 512 scores 58.4% against the 58.6% of the full-size [[Gemma 2B]] further uptrained on 60 billion tokens, while the pretrained model itself scores 61.7%, with fewer parameters and uptraining on only 60 billion tokens (Section 3.3; Appendix I).

```quote
The looped Gemma 1B model, utilizing our proposed Stepwise method, outperformed reduced-size baselines with equivalent parameter counts by up to 13.5 percentage points (51.7% vs. 38.2%). Furthermore, it even outperformed the full-size TinyLlama 1.1B and Pythia 1B models (see Figure 5(c)).
```

## Method

The source converts Gemma 2B, TinyLlama 1.1B and Pythia 1B into Recursive Transformers by keeping one block of unique layers and looping it (two blocks unless stated otherwise), initializing the shared block from the pretrained weights with the Stepwise, Average or Lower method, and uptraining on the SlimPajama dataset for 15 to 60 billion tokens (Sections 2 and 3.1). The Relaxed Recursive Transformer adds layer-specific low-rank adaptation modules to each looped layer, initialized by singular value decomposition at rank 64 to 512 (Sections 2 and 3.5). The 15-billion-token recursive models are uptrained on next-token prediction; the 60-billion-token models add a forward Kullback-Leibler distillation loss from the full-size model (Sections 3.1 and 3.6). The uptraining used AdamW with a learning rate of 2e-4, a cosine schedule with warm-up, batches of about 2 million tokens and a context length of 2048 (Appendix E). The measure is the average accuracy on seven few-shot tasks of the Language Model Evaluation Harness; the reduced-size baselines are the same architectures pretrained from scratch, on 15 billion tokens in the comparison quoted here (Appendix F, Table F.1), without knowledge distillation (Table I.2), and on 60 billion tokens in the main results of Section 3.3, with a knowledge-distillation objective (Section 3.2).

## Remarks

- The finding is what the source reports for these three models and this uptraining corpus; it is not a statement about every looped transformer, and the source says scaling to 7B and beyond is future work whose uptraining cost is unclear (Section 5).
- The comparison with the reduced-size baseline is the point of the experiment: the baseline has the same parameter count and was trained from scratch on the same number of tokens, with knowledge distillation in the 60-billion-token main results but not in the 15-billion-token comparison of Table F.1 (Table I.2), so the gain is attributed to the looping and the pretrained initialization. The source ablates the two components separately on Pythia 410M, a smaller model of the Pythia family outside the three models of the main experiments, and finds both contribute (Appendix F, Table F.3).
- The rank-512 result is an approximation of the full-rank layers of the original model: the source says the relaxed models interpolate between the full-size model and the Recursive Transformer as the LoRA rank grows (Section 3.3).
- The 13.5-point gain is between the recursive Gemma and a reduced-size model pretrained from scratch, not between the recursive Gemma and the full-size Gemma 2B; the latter is what the rank-512 relaxation approaches.
