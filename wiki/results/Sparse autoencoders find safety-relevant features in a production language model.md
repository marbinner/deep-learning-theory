---
type: result
summary: In Claude 3 Sonnet, sparse autoencoders find features for unsafe code, bias, sycophancy, deception and power seeking, and clamping them changes the model's outputs consistently with their interpretations.
rigor: empirical
provenance: published
source: "[[templeton2024scaling]]"
locator: "Section 6"
assumes: ["[[Sparse autoencoder]]", "[[Next-token prediction on text]]", "[[Causal language modeling on natural text]]"]
architectures: ["[[Transformers]]"]
unreported: [data, initialization, regime]
about: ["[[Sparse autoencoders]]"]
review: draft
---

In Claude 3 Sonnet, sparse autoencoders find features that respond to unsafe code and backdoors, to bias and slurs, to sycophancy, to deception and power seeking, and to dangerous or criminal content, and clamping these features to high or low values changes the model's output in the corresponding way: clamping the unsafe code feature to five times its maximum makes the model write a buffer overflow and fail to free memory, clamping the backdoor feature makes it write a backdoor that opens a port, clamping the secrecy feature makes it plan to lie to the user and keep a secret, and clamping the sycophantic praise feature makes it praise the user in an over-the-top fashion.

```quote
In this section, we report the discovery of such features. These include features for unsafe code, bias, sycophancy, deception and power seeking, and dangerous or criminal information. We find that these features not only activate on these topics, but also causally influence the model’s outputs in ways consistent with our interpretations.
```

## Method

The features come from the 1M, 4M and 34M feature autoencoders trained on the middle-layer residual stream of Claude 3 Sonnet. Features of interest are found with targeted prompts, with sets of prompts and negative prompts, with the cosine similarity of feature directions, and with attribution of the logit difference between two candidate completions. Each feature is then clamped to a multiple of its maximum activation, positive or negative, and the continuation is inspected.

## Remarks

The source says that the present work does not show that any feature is useful for safety, only that many seem plausibly useful, and that the existence of a feature for deception or dangerous content does not mean the model will behave in that way when it is not clamped. The model is proprietary, and the source does not report the text on which the autoencoders are trained.