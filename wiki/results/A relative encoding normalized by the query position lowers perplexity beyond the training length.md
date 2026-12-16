---
type: result
summary: Pre-train decoder-only models on C4 at 2048 tokens; FIRE, whose learned bias divides relative distance by query position, reaches lower zero-shot perplexity at 8192 tokens than T5's bias, ALiBi, Kerple, RoPE and NoPE.
rigor: empirical
provenance: published
source: "[[li2023functional]]"
locator: "Section 4.1, Figures 1, 2 and 7"
assumes: ["[[Training on shorter sequences than the test sequences]]", "[[C4]]", "[[Next-token prediction on text]]", "[[Autoregressive next-token objective]]", "[[AdamW]]"]
uses: ["[[FIRE positional encoding]]", "[[T5 relative position bias]]", "[[ALiBi]]", "[[Kerple]]", "[[RoPE]]", "[[NoPE]]"]
architectures: ["[[Transformers]]"]
shows: ["[[Length generalization (definition)]]"]
unreported: [initialization]
review: draft
---

Pre-train decoder-only transformers of 125M and 350M parameters on [[C4]] with [[autoregressive next-token objective|causal language modeling]] at sequence length 2048, with [[FIRE positional encoding|FIRE]], whose attention bias is a learned function of the relative distance divided by a normalizer that includes the query position, so that the function's input stays in $[0,1]$ for every sequence length. FIRE reaches lower zero-shot perplexity than the [[T5 relative position bias]], [[ALiBi]], [[Kerple]], [[RoPE]] and [[NoPE]] on C4, arXiv and Github at evaluation lengths from 512 to 8192, the gain being largest beyond the training length: at 8192 tokens the base model reaches 21.24 perplexity against 23.52 for the best baseline, Kerple, while RoPE degrades quickly with length (Section 4.1, Figures 1, 2 and 7 of [[li2023functional]]).

```quote
The results are shown in Fig. 1, 2, & 7. We first notice that FIRE consistently achieves lower perplexity across different model sizes, validation sequence lengths, and datasets. In comparison to existing approaches, the performance gain is particularly significant for validation sequences that are longer than training sequences (out-of-distribution sequence lengths), showing better length generalization behavior. For example, for base models trained on sequence length 2048 and evaluated on sequence length 8192, FIRE outperforms the best baseline method, Kerple, by 2.28 points (21.24 v.s. 23.52 perplexity).
```

## Method

The models are decoder-only transformers with 125M (base) and 350M (large) parameters pretrained on C4 at sequence length 2048, and zero-shot perplexity is evaluated in a single forward pass without sliding window tricks at lengths 512, 1024, 2048, 4096 and 8192 on C4, arXiv and Github (Section 4.1). The source's training recipe lists the AdamW optimizer, with learning rates $6\times 10^{-4}$ and $3\times 10^{-4}$ for the base and large models (Appendix C.1, Table 9). The MLP of FIRE has hidden size 32 in all experiments (Section 4). The base model is also compared with YaRN, which needs tuning on long sequences; the other methods, including FIRE, are evaluated without tuning (Section 4.1).

## Remarks

- The source reports that the normalization keeps the input of the learned bias function inside the domain seen during training, so longer sequences sample the same function more finely rather than extrapolating outside it (Section 3.1).
- The source proves that for any finite sequence length, FIRE can represent T5's relative bias, ALiBi, Kerple or Sandwich exactly (Theorem 3.1); that is an expressiveness statement, not a claim that training finds the same bias.
- The comparison holds at one architecture family and at model sizes up to 350M parameters; the paper also fine-tunes the 2048-token checkpoints at 8192 tokens on SCROLLS, where FIRE's average is best by over 1.0 point, and presents that as adaptation rather than zero-shot generalization (Sections 4.2 and footnote 6).
- The initialization is not reported in the main text, so it is listed as unreported.
