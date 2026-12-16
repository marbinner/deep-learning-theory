---
type: result
summary: On held-out WebText, nucleus sampling of GPT-2 Large gives text closer to human perplexity, diversity and human evaluation than maximization or pure sampling.
rigor: empirical
provenance: published
source: "[[holtzman2020curious]]"
locator: "Abstract; Sections 5.3 and 6.1; Table 1"
assumes: ["[[WebText]]", "[[A pretrained transformer language model]]", "[[Next-token prediction on text]]", "[[Next-token prediction (definition)]]", "[[Nucleus sampling]]"]
unreported: [initialization, regime]
about: ["[[Neural text degeneration]]"]
models: []
architectures: ["[[Transformers]]"]
review: draft
---

On held-out [[WebText]] documents, [[Nucleus sampling|nucleus sampling]] of GPT-2 Large with threshold 0.95 yields perplexity 13.13 against 12.38 for human text, Self-BLEU 0.32 against 0.31, Zipf coefficient 0.95 against 0.93 and repetition 0.36% against 0.28%, and it obtains the highest HUSE score (0.97) among the compared decoding methods (Table 1). The source concludes that only nucleus sampling satisfies all its distributional criteria for desirable generations over its reasonable parameter range (Section 5.3).

```quote
To address this we propose Nucleus Sampling, a simple but effective method to draw
considerably higher quality text out of neural language models than previous decoding strategies.
Our approach avoids text degeneration by truncating the unreliable tail of the probability distribution, sampling from the dynamic nucleus of tokens containing the vast majority of the probability mass.
[...]
Our results show that (1) maximization is an inappropriate decoding objective for open-ended text generation, (2) the probability distributions of the best current language models have an unreliable tail which needs to be truncated during generation and (3) Nucleus Sampling is currently the
best available
decoding strategy for generating long-form text that is both high-quality — as measured by human evaluation — and as diverse as human-written text.
```

## Method

The source uses GPT-2 Large (762 million parameters), trained on WebText, and generates 5,000 passages of at most 200 tokens conditioned on the initial paragraph of held-out WebText documents (Section 4.1). Nucleus sampling is compared with greedy decoding, beam search, stochastic beam search, pure sampling, temperature sampling and top-k sampling on perplexity, Self-BLEU, Zipf coefficient, repetition percentage and HUSE (Table 1). HUSE combines a discriminator trained on the model's probability and human typicality judgments, with 200 generations per decoding algorithm annotated by 20 annotators each; top-k and nucleus sampling are interpolated with mass 0.1 before computing HUSE (Section 6.1).

## Remarks

- The source finds that top-k sampling needs large values of k to match human distributional statistics, which produces high variance in likelihood and incoherence, while nucleus sampling matches reference perplexity through tuning its threshold (Sections 3.2 and 4.2).
- The conclusion about nucleus sampling is empirical and is tied to the source's metrics and selected parameter range; it is not a proof that every truncated distribution avoids degeneration.
