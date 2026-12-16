---
type: result
summary: Scrubbing linearly available part-of-speech information from every layer of Pythia and LLaMA models raises perplexity across all models tested, while erasing a random subspace has little effect.
rigor: empirical
provenance: published
source: "[[belrose2023leace]]"
locator: "Section 6.2 and Table 1"
assumes: ["[[The Pile]]", "[[RedPajama]]", "[[Coarse part-of-speech label]]", "[[Concept scrubbing]]", "[[Autoregressive next-token objective]]"]
unreported: [initialization, regime]
architectures: ["[[Transformers]]"]
about: ["[[Concept erasure]]"]
review: draft
---

Applying [[Concept scrubbing]] with [[Least-squares concept erasure]] to the input of each transformer block of Pythia and LLaMA models raises perplexity substantially on all seven models tested, whereas erasing a random subspace of the same rank as the cross-covariance has little to no effect. The source reads this as strong evidence that autoregressive language models rely on linearly encoded part-of-speech information.

```quote
We find strong evidence that autoregressive language models heavily rely on linearly encoded part-of-speech information. While erasing a randomly selected subspace has little to no effect on language modeling performance, scrubbing away part-of-speech information induces a large increase in perplexity across all models (Table 1).
```

## Method

The experiments use the validation split of [[The Pile]] for Pythia 160M, 1.4B, 6.9B and 12B and the RedPajama replication of the LLaMA pretraining corpus for LLaMA 7B, 13B and 30B, with slices of 2 to the power 22 tokens for fitting the erasure parameters and another slice of the same size for evaluation. Coarse part-of-speech tags are generated with the SpaCy tagger, the erasure is applied to the input of each transformer block immediately after normalization is applied (LayerNorm or RMSNorm), and perplexity is reported in bits per UTF-8 byte; the control erases a random subspace of the same rank, sampled fresh for each minibatch and applied at each layer (Sections 6.1 and 6.2, Table 1).

## Remarks

- Table 1 reports the effect separately for each of the seven models, in bits per UTF-8 byte; the source also compares with full-rank Spectral Attribute Removal, which raises perplexity more (Section 6.2).
- The source's Section 6.2 finding is about the effect of erasing part-of-speech information on language-model loss, not a demonstration that a behavioral task changes; the authors call for tests on narrower concepts and behavioral outcomes (Section 7).
