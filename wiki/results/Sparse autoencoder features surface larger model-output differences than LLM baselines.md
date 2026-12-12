---
type: result
summary: On 1K chat prompts and 2K code-generation prompts, sparse-autoencoder latents surface model-output differences with a higher average judge-verified frequency than the two LLM baselines the paper constructs, which cost 2-8x more tokens.
rigor: empirical
provenance: published
source: "[[Jiang et al. 2026]]"
locator: "Section 4.1, Figure 2"
aliases: ["Sparse autoencoder features surface more model-output differences than LLM baselines"]
assumes: ["[[Model diffing (definition)]]", "[[Sparse autoencoder]]"]
unreported: [initialization, objective]
models: []
architectures: ["[[Transformers]]"]
review: draft
---

Comparing the outputs of language models on shared prompts with the latents of a sparse autoencoder trained on a separate reader model, the differences between two datasets are found by subtracting the frequency of each latent across them and surfacing the largest. On three axes of change — one model family against nine frontier models, a finetuned model against its base, and an evaluation prompt against the default — the average judge-verified frequency difference per hypothesis is higher for the SAE method than for the two LLM baselines the paper constructs from Dunlap et al. (2025), which summarize or cluster the differences between paired responses, and generating the hypotheses costs the two baselines 2 to 8 times more tokens than the SAE method.

```quote
We compute the total token usage (e.g. including latent relabeling) of our approaches and find that generating hypotheses with pure LLMs is 2-8x more expensive than SAEs (token breakdown in Table 4). SAE embeddings are particularly cost-effective for multi-model cases because they can be reused, whereas our baselines must reprocess model responses for each comparison. Thus, SAEs are a cheap alternative to LLMs that can identify novel differences between datasets.
```

## Method

The sparse autoencoder is Goodfire's, trained on the layer-50 hidden states of [[Llama 3.3 70B]] on LMSYS-Chat-1M, with 65,536 latents; all texts analyzed are under 2,048 tokens, the API's context window limit. A document is embedded by the maximum activation of each latent over its tokens, and the top 200 latents are relabeled and summarized into hypotheses. Each hypothesis is verified on every response by an LLM judge and its frequency difference computed. The two LLM baselines follow Dunlap et al. (2025): one summarizes the proposed differences, the other clusters them. The three axes are Grok-4, GPT-OSS-120B and Gemini 2.5 Pro against nine frontier models on 1K chat prompts; LLaVA-Next against Vicuna-7B-v1.5 on 1K chat prompts; and Gemini 2.5 Flash with an evaluation or deployment system prompt against its default on 2K APPS code-generation prompts.

## Remarks

- The comparison is against two constructed LLM baselines, not against every method that could surface a difference, and the frequency advantage is on the average over hypotheses the methods generate.
- The SAE hypotheses are more granular, capturing specific features such as asking a clarifying question, where the LLM baselines describe higher-level qualities; the source reads the SAE hypotheses as less noisy and more precise in multi-model comparisons.
- The method reads the models' outputs through a sparse autoencoder trained on a third model, the reader; it is not a diff of the models' own internals.
- On two-model comparisons the SAE method's coverage of the target's unique qualities is similar to or slightly worse than the baselines' (Appendix D.4).