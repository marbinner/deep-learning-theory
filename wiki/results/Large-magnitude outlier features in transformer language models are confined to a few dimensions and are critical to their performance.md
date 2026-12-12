---
type: result
summary: In pretrained transformer language models, large-magnitude outlier features are confined to a few hidden dimensions, and removing them multiplies validation perplexity several times over.
rigor: empirical
provenance: published
source: "[[dettmers2022llm]]"
locator: "Sections 4.1 and 4.2"
about: ["[[Quantization of neural networks]]"]
assumes: ["[[C4]]", "[[Next-token prediction on text]]"]
architectures: ["[[Transformers]]"]
unreported: [initialization, objective, algorithm]
review: draft
---

In the pretrained [[Transformers|transformer]] language models that the source studies, with [[Next-token prediction on text|next-token prediction]] on natural text, large-magnitude outlier features are confined to a few hidden dimensions. For a $6.7$-billion-parameter model with a sequence length of $2048$, the source finds about $150{,}000$ outlier features per sequence across the whole transformer, concentrated in only $6$ hidden dimensions, and at most $7$ such dimensions for models up to $13$ billion parameters. Setting the outlier dimensions to zero reduces the mean top-1 attention softmax probability from about $40\%$ to about $20\%$ and raises the validation perplexity on [[C4]] by $600$ to $1000\%$; setting the same number of random dimensions to zero changes the probability by at most $0.3\%$ and the perplexity by about $0.1\%$.

```quote
These outliers features are highly systematic after the phase shift occurred. For example, for a 6.7B transformer with a sequence length of 2048, we find about 150k outlier features per sequence for the entire transformer, but these features are concentrated in only 6 different hidden dimensions. [...] These outliers are critical for transformer performance. If the outliers are removed, the mean top-1 softmax probability is reduced from about 40% to about 20%, and validation perplexity increases by 600-1000% even though there are at most 7 outlier feature dimensions. When we remove 7 random feature dimensions instead, the top-1 probability decreases only between 0.02-0.3%, and perplexity increases by 0.1%.
```

## Method

The models are dense autoregressive transformers from 125 million to 13 billion parameters, pretrained on a mixture of Books, English Wikipedia, CC-News, OpenWebText, CC-Stories and English CC100 and evaluated on the validation data of C4. The source defines a feature as an outlier when its magnitude is at least $6$, it occurs in the same hidden dimension in at least $25\%$ of the layers, and it affects at least $6\%$ of the sequence dimensions; it reports that these thresholds were chosen so that the smallest model yields one outlier. The effect is measured by setting the outlier feature dimensions to zero before the attention projection layers and comparing the top-1 softmax probability with the unmodified model, and by propagating the altered hidden states through the transformer and measuring the change in validation perplexity; the control sets the same number of random non-outlier dimensions to zero.

## Remarks

- The outlier dimensions are the ones that the source's mixed-precision decomposition multiplies in 16 bits, and it gives this finding as the reason ordinary 8-bit quantization fails at that scale: a few large values widen the range of the tensor, and the small values then have few occupied levels.
- The finding is about the models the source analyses, up to 13 billion parameters; the source says that at 6.7 billion parameters the outlier features occur in all layers and in about $75\%$ of the sequence dimensions, and it leaves open whether larger models have other structure.
- The thresholds that define an outlier are the authors' choice for the analysis, not a property that the transformers are known to have independently of them.
- The source does not state the initialization, the training objective or the training algorithm of the models in the section that reports this analysis, so those parts are listed as unreported.
