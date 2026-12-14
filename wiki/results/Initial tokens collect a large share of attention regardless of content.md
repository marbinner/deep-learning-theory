---
type: result
summary: In autoregressive LLMs, beyond the first two layers most layers and heads give a large share of the attention score to the initial tokens regardless of their content, and replacing those tokens by linebreak tokens keeps the share.
rigor: empirical
provenance: published
source: "[[xiao2024efficient]]"
locator: "Appendix F, Figure 12; Section 3.1, Figures 2 and 3, Tables 1 and 2"
unreported: [data, target, initialization, regime]
architectures: ["[[Transformers]]"]
shows: ["[[Attention sinks]]"]
review: draft
---

In autoregressive transformer language models trained on text with a rotary or ALiBi positional encoding — the attention-share measurement is on Llama-2-7B and Llama-2-70B; the MPT, Falcon and Pythia families enter through the streaming-perplexity results (Figures 3 and 5) — the attention of the majority of layers and heads puts a large share of its weight on the initial tokens of the sequence, whatever those tokens' content: in Llama-2-7B over 256 sentences of length 16, beyond the bottom two layers the model "consistently focuses on the initial tokens across all layers and heads", and at length 4096 the attention of the 4096th token on the first token is "significantly high, often exceeding half of the total attention, except for the two bottom layers", which "empirically substantiates the preferential focus on the first token by the majority of layers and heads". The share follows the position, not the content: replacing the first four tokens of Llama-2-13B by linebreak tokens still leaves the model attending to them, with perplexity 5.60 on 65K tokens of PG-19 against 5.40 with the original tokens, once the window cache is refilled with either.

```quote
To understand the failure of window attention, we find an interesting phenomenon of autoregressive LLMs: a surprisingly large amount of attention score is allocated to the initial tokens, irrespective of their relevance to the language modeling task, as visualized in Figure 2. We term these tokens “attention sinks". [...] We find that, beyond the bottom two layers, the model consistently focuses on the initial tokens across all layers and heads. [...] Notably, the attention scores for the first token are significantly high, often exceeding half of the total attention, except for the two bottom layers.
```

## Method

The attention maps are averages of the attention logits over 256 sentences of length 16 (Figure 2, Llama-2-7B; the same for length 128 in Appendix E and for Llama-2-70B in Appendix G), and for long inputs the attention of the 4096th token on the first token is averaged over 256 sentences of length 4096 with the standard deviation across the heads of a layer (Appendix F, Figure 12). The substitution experiment replaces the first four tokens of the first book of PG-19 (65K tokens) by linebreak tokens and measures perplexity for cache configurations of $x$ initial tokens and $y$ recent tokens (Table 1). For the long-input case, Table 2 evaluates the perplexity of cache configurations of one, two, four and eight initial tokens on 400K tokens of the concatenated PG-19 test set; one or two initial tokens do not fully restore the perplexity, and four generally suffice.

## Remarks

The paper does not state the sink threshold numerically; Figure 12's "often exceeding half of the total attention" is its quantitative statement for Llama-2. One or two initial tokens do not fully restore perplexity where four do (Llama-2-7B: 11.88 and 10.51 against 9.59), which the source reads as the model using several initial tokens because its pre-training gave no uniform starting token. The phenomenon is not confined to these models: the source reports it also in BERT-base-uncased, whose attention falls disproportionately on the `[SEP]` token in most layers (Appendix H), and cites the parallel high-norm tokens of vision transformers.
