---
type: result
summary: A recursive Gemma 1B built by looping one block of nine layers beats a reduced-size Gemma pretrained from scratch by up to 13.5 points of few-shot accuracy, and a relaxed rank-512 variant matches full Gemma 2B.
rigor: empirical
provenance: published
source: "[[bae2025]]"
locator: "Section 3.4"
assumes: []
architectures: ["[[Transformers]]"]
unreported: [target]
about: ["[[Looped transformers]]"]
review: draft
---

Convert a pretrained transformer into a looped transformer that keeps one block of unique layers and repeats it, initialized from the pretrained weights and uptrained on a smaller corpus, and measure its few-shot accuracy against the same architecture at the same parameter count trained from scratch: the recursive Gemma 1B, two blocks of nine layers, outperformed the reduced-size baselines with equivalent parameter counts by up to 13.5 percentage points of average few-shot accuracy (51.7% versus 38.2%), and beat the full-size TinyLlama 1.1B and Pythia 1B ([[bae2025]], Section 3.4). A Relaxed Recursive Transformer, with depth-wise low-rank adaptation modules added to the tied block, reaches accuracy on par with the original full-size model: the relaxed Gemma with rank 512 scores 58.4% against the 58.6% of Gemma 2B pretrained on 3 trillion tokens, with fewer parameters and uptraining on only 60 billion tokens (Section 3.3).

```quote
The looped Gemma 1B model, utilizing our proposed Stepwise method, outperformed reduced-size baselines with equivalent parameter counts by up to 13.5 percentage points (51.7% vs. 38.2%). Furthermore, it even outperformed the full-size TinyLlama 1.1B and Pythia 1B models (see Figure 5(c)).
```

## Method

The source converts Gemma 2B, TinyLlama 1.1B and Pythia 1B into Recursive Transformers by keeping one block of unique layers and looping it (two blocks unless stated otherwise), initializing the shared block from the pretrained weights with the Stepwise, Average or Lower method, and uptraining on the SlimPajama dataset for 15 to 60 billion tokens (Sections 2 and 3.1). The Relaxed Recursive Transformer adds layer-specific low-rank adaptation modules to each looped layer, initialized by singular value decomposition at rank 64 to 512 (Sections 2 and 3.5). The measure is the average accuracy on seven few-shot tasks of the Language Model Evaluation Harness; the reduced-size baselines are the same architectures pretrained from scratch on 60 billion tokens with a knowledge-distillation objective (Section 3.1).

## Remarks

- The finding is what the source reports for these three models and this uptraining corpus; it is not a statement about every looped transformer, and the source says scaling to 7B and beyond is future work whose uptraining cost is unclear (Section 4).
- The comparison with the reduced-size baseline is the point of the experiment: the baseline has the same parameter count and was trained on the same number of tokens with distillation, so the gain is attributed to the looping and the pretrained initialization. The source ablates the two components separately on Pythia 410M, a model outside the three families of the main experiments, and finds both contribute (Appendix F, Table F.3).
- Of the six parts of the setup, the source reports five: the uptraining data (SlimPajama, 15 to 60 billion tokens, Sections 3.1 and Appendix E), the initialization (Stepwise, Average or Lower from the pretrained weights, with SVD initialization for the LoRA modules, Sections 2 and 3.3), the objective (a knowledge-distillation objective for the reduced-size baselines and next-token prediction for the recursive models, Section 3.1 and Appendix E), the algorithm (AdamW, Appendix E) and the regime (uptraining of a pretrained model, evaluated few-shot, Sections 3.1 and Appendix E). The target is not reported: the source evaluates on seven few-shot tasks but names no target condition (Section 3.1, Appendix E), so `target` is listed under `unreported`.
- The rank-512 result is an approximation of the full-rank layers of the original model: the source says the relaxed models interpolate between the full-size model and the Recursive Transformer as the LoRA rank grows (Section 3.3).
- The 13.5-point gain is between the recursive Gemma and a reduced-size model pretrained from scratch, not between the recursive Gemma and the full-size Gemma 2B; the latter is what the rank-512 relaxation approaches.
