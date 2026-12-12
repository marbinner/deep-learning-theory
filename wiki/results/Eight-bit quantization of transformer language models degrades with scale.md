---
type: result
summary: On C4, 8-bit quantization of transformer language models loses perplexity as the models grow, while the source's mixed-precision decomposition keeps the floating-point perplexity.
rigor: empirical
provenance: published
source: "[[dettmers2022llm]]"
locator: "Section 3.4 and Table 1"
about: ["[[Quantization of neural networks]]"]
assumes: ["[[C4]]", "[[Post-training quantization]]", "[[Uniform affine quantization]]", "[[Next-token prediction on text]]"]
architectures: ["[[Transformers]]"]
unreported: [initialization, objective]
review: draft
---

For dense autoregressive [[Transformers|transformer]] language models from 125 million to 13 billion parameters, [[Post-training quantization]] of the weights and activations to 8 bits with absmax, row-wise or zeropoint quantization raises the C4 validation perplexity above the 32-bit one at every size, and at 13 billion parameters the quantized model is worse than the smaller quantized one: the absmax perplexity is $19.08$ against $14.59$ at $6.7$ billion parameters, and row-wise is $16.49$ against $14.13$. Zeropoint quantization fails beyond $6.7$ billion parameters, where its perplexity rises from $13.49$ to $13.94$ instead of falling with scale. The source's method, LLM.int8(), which multiplies the outlier feature dimensions in 16 bits and the remaining values in 8 bits, keeps the validation perplexity of the 32-bit model at every size it tests from 125 million to 13 billion parameters in the same comparison.

```quote
The main language modeling perplexity results on the 125M to 13B Int8 models evaluated on the C4 corpus can be seen in Table 1. We see that absmax, row-wise, and zeropoint quantization fail as we scale, where models after 2.7B parameters perform worse than smaller models. Zeropoint quantization fails instead beyond 6.7B parameters. Our method, LLM.int8(), is the only method that preserves perplexity. As such, LLM.int8() is the only method with a favorable scaling trend.
```

## Method

The models are dense autoregressive transformers between 125 million and 13 billion parameters, pretrained in fairseq on a mixture of Books, English Wikipedia, CC-News, OpenWebText, CC-Stories and English CC100. The source quantizes the feed-forward and attention projection layers to 8 bits after training and measures the perplexity of the quantized model on the validation data of [[C4]], which is a subset of Common Crawl. The comparison includes absmax quantization, row-wise quantization, zeropoint quantization, the source's vector-wise quantization, and each of them with the mixed-precision decomposition; the 32-bit model is the baseline. The source also evaluates OPT models from 125 million to 175 billion parameters on zeroshot tasks, where it reports that LLM.int8() maintains the 16-bit accuracy and the baseline 8-bit absmax vector-wise method degrades to random performance.

## Remarks

- The failure is a property of the quantizers the source compares, not of 8-bit storage in general: the source reports that its own combination of vector-wise quantization and mixed-precision decomposition keeps the perplexity at every size it tests. The source gives the reason for the failure in Section 4.2: the range of the quantization distribution becomes too large when a few outlier features are present, so that most quantization bins are empty and small values are quantized to zero.
- The perplexity is measured on C4, a corpus of English text; the source's zeroshot evaluation uses OPT models and the EleutherAI harness. Both are in the paper's scope, and the statement above is about the perplexity comparison.
- The source does not state the initialization or the training objective of the pretrained models in the section that reports the quantization results, so those parts are listed as unreported. The models are pretrained before quantization, and the finding is about the quantized copies of them.
