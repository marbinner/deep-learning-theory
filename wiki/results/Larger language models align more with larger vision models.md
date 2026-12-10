---
type: result
summary: Language models that score better on language modeling align more with stronger vision models, as measured by mutual nearest-neighbour alignment on paired Wikipedia images and captions.
rigor: empirical
provenance: published
source: "[[huh2024platonic]]"
locator: "Section 2.3, Figure 3"
shows: ["[[Representational similarity]]"]
architectures: ["[[Transformers]]"]
unreported: [data, target, initialization, algorithm, regime]
review: draft
---

A better language model aligns more with a better vision model: across a suite of language and vision models trained on their own modalities, the mutual nearest-neighbour alignment between a language model and a vision model on paired Wikipedia images and captions grows linearly with the language model's language-modeling score, measured as one minus bits-per-byte over 4M tokens of OpenWebText. The converse also holds: the better a vision model is, the more it aligns with language models. The CLIP models, which are trained with explicit language supervision, sit above this trend, and their alignment decreases after being fine-tuned on ImageNet classification (the source labels these CLIP (I12K ft)).

```quote
The results show a linear relationship between language-vision alignment and language modeling score, where a general trend is that more capable language models align better with more capable vision models. We find that CLIP models, which are trained with explicit language supervision, exhibit a higher level of alignment. However, this alignment decreases after being fine-tuned on ImageNet classification (labeled CLIP (I12K ft)).
```

## Method

The alignment is measured on the Wikipedia captions dataset, which pairs each image with its caption; the two kernels compared are the inner products of the image embeddings of the vision model and the inner products of the caption embeddings of the language model over the same pairs, and the metric is the mean intersection of the two kernels' mutual $k$-nearest-neighbour sets, normalized by $k$. The x-axis is the language-modeling performance, one minus bits-per-byte, computed over 4M tokens of OpenWebText.

## Remarks

- The relationship is reported as a trend across models of many architectures and sizes, not as a controlled comparison. The source reports the architectures of the suite — ViT vision models and the BLOOM, LLaMA and OpenLLaMA language families, all transformer-based (Section C.2) — and their training objectives (language modeling for the language models, and the contrastive and language-supervised objectives of the vision models, including CLIP's explicit language supervision), but not the training data, target, initialization, algorithm or size of each model, so those parts are listed as unreported and are not conditions of this finding.
- The direction of the relation is not established by this measurement alone: both alignment and language-modeling score could grow with a common cause, such as scale or data quality.
- A fine-tuned CLIP aligns less than the CLIP models the source measured before fine-tuning, which the source reads as evidence that alignment does not survive every change of objective.