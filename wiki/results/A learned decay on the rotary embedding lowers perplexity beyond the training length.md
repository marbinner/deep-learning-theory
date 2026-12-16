---
type: result
summary: Train a 1024-token transformer language model with xPos, which adds an exponential decay to the rotary embedding, and its perplexity keeps falling at 2048 and 4096 tokens where RoFormer and sinusoidal models degrade.
rigor: empirical
provenance: published
source: "[[sun2023length]]"
locator: "Section 4.2, Table 2"
assumes: ["[[Training on shorter sequences than the test sequences]]", "[[The Pile]]", "[[Next-token prediction on text]]", "[[Autoregressive next-token objective]]", "[[Adam]]"]
uses: ["[[xPos]]", "[[RoPE]]", "[[ALiBi]]", "[[Sinusoidal positional encoding]]"]
architectures: ["[[Transformers]]"]
shows: ["[[Length generalization (definition)]]"]
unreported: [initialization]
review: draft
---

Pre-train decoder-only transformer language models of 1024 hidden dimensions, 16 heads and 24 layers from scratch on a subset of [[The Pile]], with a maximum training length of 1024 tokens and [[autoregressive next-token objective|next-token prediction]], and evaluate zero-shot perplexity on arXiv documents at lengths from 256 to 4096 tokens. With [[xPos]], which adds an exponential decay to the [[RoPE|rotary position embedding]], perplexity falls monotonically across the evaluation lengths, from 23.31 at 1024 tokens to 21.6 at 2048 and 20.73 at 4096; with RoFormer it rises from 25.52 at 1024 to 73.6 at 2048 and 294.45 at 4096, and a sinusoidal transformer reaches 132.63 and 1283.79 at those two lengths (Section 4.2, Table 2 of [[sun2023length]]). At 2048 and 4096 tokens the comparison uses blockwise causal attention for every encoding (Section 4.2).

```quote
Table 2:
Results of perplexity with different lengths.
The language models are trained with a length of 1024 and then evaluated on various lengths.
LeX obtains better performance not only on shorter texts (i.e., interpolation) but also on longer texts (i.e., extrapolation). [...] xPos shows a stable decrease when the sequence length increases, which satisfies the assumption that a longer context makes the prediction better. While others’ perplexity increases when the input length is 4096.
```

## Method

The models have 1024 hidden dimensions, 16 heads and 24 layers, trained on a subset of the Pile (Books3, OpenWebText2, Stack Exchange, PubMed Abstracts, Wikipedia, Gutenberg, BookCorpus2, NIH ExPorter and Pile-CC) with maximum length 1024, learning rate $3\times 10^{-4}$ with polynomial decay, global batch size 512, and the Adam optimizer (Section 4.1). For lengths 2048 and 4096, all position encodings are evaluated with blockwise causal attention, which divides queries into blocks of 512 tokens that attend to themselves and to the preceding block, reusing keys and values (Sections 3.3 and 4.2). Perplexity is computed on the first 4096 tokens of arXiv documents divided into the target length (Section 4.2).

## Remarks

- The source names the method LeX Transformer, built on xPos (Section 4.2).
- The evaluation of the extrapolation lengths includes blockwise causal attention for every method, so the table compares the encodings together with that inference procedure; the paper reports that xPos without it reaches 28.43 perplexity at 4096 tokens (Table 5).
- The source attributes xPos's advantage to damping the oscillation of the high-frequency rotary dimensions so that the expected attention score decays with distance (Section 3.2).
- The initialization is not reported, so it is listed as unreported.
