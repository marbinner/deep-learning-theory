---
type: result
summary: On held-out WebText, pure sampling from GPT-2 Large produces incoherent text with higher perplexity than human text, which the source attributes to the unreliable tail of low-probability tokens.
rigor: empirical
provenance: published
source: "[[holtzman2020curious]]"
locator: "Section 1; Section 4.2"
assumes: ["[[WebText]]", "[[A pretrained transformer language model]]", "[[Next-token prediction on text]]", "[[Next-token prediction (definition)]]", "[[Pure sampling from a language model]]"]
unreported: [initialization, regime]
shows: ["[[Neural text degeneration]]"]
models: []
architectures: ["[[Transformers]]"]
review: draft
---

On held-out [[WebText]] documents, [[Pure sampling from a language model|pure sampling]] from GPT-2 Large produces text that is incoherent and almost unrelated to the context, and the perplexity of the generated text (22.73) is worse than that of human text (12.38, Table 1). The source attributes this to the "unreliable tail": tens of thousands of candidate tokens with relatively low probability that are over-represented in the aggregate when the full distribution is sampled (Section 1).

```quote
Perhaps equally surprising is the right side of Figure 1, which shows that pure sampling — sampling directly from the probabilities predicted by the model — results in text that is incoherent and almost unrelated to the context. Why is text produced by pure sampling so degenerate? In this work we show that the “unreliable tail” is to blame. This unreliable tail is composed of tens of thousands of candidate tokens with relatively low probability that are over-represented in the aggregate.
[...]
We see that perplexity of text obtained from pure sampling is worse than the perplexity of the gold. This indicates that the model is confusing itself: sampling too many unlikely tokens and creating context that makes it difficult to recover the human distribution of text, as in Figure 1. Yet, setting the temperature lower creates diversity and repetition issues, as we shall see in §5. Even with our relatively fine-grained parameter sweep, Nucleus Sampling obtains closest perplexity to human text, as shown in Table 1.
```

## Method

The source samples 5,000 passages of at most 200 tokens from GPT-2 Large (762 million parameters), conditioned on the initial paragraph of held-out WebText documents, and measures perplexity under the same model, along with repetition and distributional statistics (Section 4.1, Table 1). Pure sampling is compared with maximization-based decoding, temperature sampling, top-k sampling and nucleus sampling.

## Remarks

- Pure sampling has low repetition and is closest to human text in the source's Zipf vocabulary analysis, but its text is judged incoherent and has higher perplexity than human text (Sections 4.2, 5.1 and Table 1).
- The source contrasts this failure with the repetition of maximization-based decoding: pure sampling errs by sampling the low-probability tail, while maximization errs by staying in a high-probability loop (Sections 1 and 4.3).
