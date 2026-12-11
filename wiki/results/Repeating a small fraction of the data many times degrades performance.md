---
type: result
summary: When a small fraction of the training data is repeated many times while the rest is unique, the test loss shows a double descent in the number of repeats, peaking where the repeated data begins to be memorized.
rigor: empirical
provenance: published
source: "[[hernandez2022scaling]]"
locator: "Section 2 and Figure 2"
assumes: ["[[400-billion-token mixture of web text and books]]", "[[Next-token prediction on text]]", "[[Cross-entropy of the next token]]"]
architectures: ["[[Transformers]]"]
unreported: ["initialization", "algorithm"]
shows: ["[[Double descent]]"]
review: draft
---

For transformer language models trained on [[Next-token prediction on text|next-token prediction on text]] with the [[cross-entropy of the next token]], on the [[400-billion-token mixture of web text and books|400-billion-token mixture]], in which most of the training tokens are unique and a small fraction are repeats of a subset — in the runs of Figure 2, 90 per cent unique and 10 per cent repeated — the test loss shows a double descent in the number of times the subset is repeated. Repeating it a few times costs little, repeating it very many times costs little, and there is a peak in between: for an 800-million-parameter model the peak is at about 100 repeats of 0.1 per cent of the data, and there the model performs nearly as badly as a 340-million-parameter one. The peak coincides with the training loss on the repeated subset approaching zero. The paper fits the boundary of the degraded region with a power law in which the number of epochs at the boundary falls as the model size to the power $-0.50$ on one side and $-0.56$ on the other.

```quote
Repeated data induces a strong double descent phenomenon. [...] Figure 2 (left) shows that when we train on 10% repeated data and vary the frequency of repetition (or equivalently the number of epochs of repeated data), there is a specific range of repetition frequency for which damage to model performance is maximized. The range depends on the model size but for a 800M parameter model it occurs at roughly 100x repeats of 0.1% of the data, and degrades performance nearly to that of a 340M parameter model.
```

## Method

The models are decoder-only transformers of up to 800 million parameters, trained for 100 billion tokens with an 8192-token context and the GPT-2 tokenizer, on a corpus of about 400 billion tokens: 55 per cent heavily filtered Common Crawl, 32 per cent internet books and smaller distributions from the Pile. The model size, the size of the repeated subset and the fraction of tokens that come from it are each varied over two to three orders of magnitude, so that the same fraction of tokens can be a large subset repeated a few times or a tiny subset repeated a thousand times (Figure 1 and Section 3). The test set is a held-back part of the corpus that contains none of the repeated data. The boundary of the degraded region is fitted as a power law in the model size over the scans at 3, 10, 20, 50 and 90 per cent repeated data (Figure 4 and Appendix A).

## Remarks

- The paper's explanation is a trade-off between memorizing and generalizing: driving the loss on even a small repeated subset to zero can be worth more than the damage it does to the rest of the distribution, and the peak is where the subset is small enough to memorize and large enough for the memorization to consume a large share of the model's capacity (Section 5.1).
- The damage is not uniform across behaviours: at 3 per cent repeated data the effective model size falls by up to a factor of three on a copying evaluation while it falls by at most 15 per cent on the test loss, and the paper associates this with the degradation of induction heads (Section 2).
- The setting differs from that of [[Data-constrained scaling laws|data-constrained scaling]]: the paper repeats a small fraction of the data while the rest is seen once, and [[muennighoff2023scaling]] repeats the entire available corpus. [[muennighoff2023scaling]] says that repeating a fraction may need an additional parameter for the repeated fraction and for when in training the repetition happens (Appendix Q).
- The paper also reports epoch-wise double descent in the same runs: the loss falls, rises and falls again as training passes through the pessimal number of repeats (Figure 3).
