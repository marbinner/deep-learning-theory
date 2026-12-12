---
type: result
summary: "A 1.5-billion-parameter model trained on deduplicated C4 emits memorized training text about ten times less often than the same model trained on the original C4."
rigor: empirical
provenance: published
source: "[[lee2022deduplicating]]"
locator: "Section 6.2, Table 4"
assumes: ["[[C4]]", "[[Next-token prediction on text]]", "[[Cross-entropy of the next token]]", "[[Adafactor]]"]
unreported: [initialization]
shows: ["[[Memorization of training data]]"]
architectures: ["[[Transformers]]"]
review: draft
---

Train a 1.5-billion-parameter decoder-only Transformer on [[C4]] for about two epochs, once on the original corpus and once on each of two deduplicated versions: one with near-duplicate documents removed by MinHash and one with duplicated 50-token substrings removed by exact matching. Generate 100,000 sequences of up to 512 tokens with no prompt, and count a generated token as memorized when it lies in a 50-token substring that occurs exactly in the training data. On the original C4, over 1% of generated tokens are part of such a sequence; on either deduplicated corpus the fraction is about 0.1%, a reduction by a factor of about ten.

```quote
When generating 100k sequences with no prompting, over $1\%$ of the tokens emitted from a model trained on the original dataset are part of a 50-token long sequence copied directly from the training dataset. This drops to $0.1\%$ for the deduplicated datasets.
```

## Method

The models are 1.5B-parameter "XL" decoder-only Transformers of the T5 codebase, trained for about two epochs on C4-Original, C4-NearDup and C4-ExactSubstr, with a byte-pair vocabulary of 50,000 tokens trained on C4-NearDup and a maximum sequence length of 512 (Section 6). Generation uses top-`k` sampling with `k = 50`, with no prompt, 100,000 sequences of up to 512 tokens each. A generated token is counted as memorized if it belongs to a 50-token substring that is contained exactly in the training data of the model (Section 6.2, Table 4). With a 32-token prompt drawn from a duplicated training example, the original model reproduces the ground-truth continuation more than 40% of the time, and both deduplicated models still copy more often from duplicated prompts than from unique ones (Section 6.2, Figure 3).

## Remarks

- The deduplication methods are exact substring matching over a suffix array and approximate whole-document matching with MinHash; both are applied to C4, RealNews, LM1B and Wiki-40B (Sections 4 and 5).
- Deduplication does not hurt perplexity: the models trained on deduplicated C4 have no worse validation perplexity, and exact-substring deduplication lowers the XL model's perplexity on Wiki-40B by almost 3 points (Section 6.1).
- The authors note that deduplication is not complete and that some duplicates survive both methods, so the reduction is not a guarantee that no memorized text remains (Section 4).
- The source does not report the initialization of the models, and the optimizer and schedule are those of the T5 codebase rather than choices of this paper.
