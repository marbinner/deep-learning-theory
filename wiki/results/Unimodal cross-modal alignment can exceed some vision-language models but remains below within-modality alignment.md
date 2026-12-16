---
type: result
summary: On COCO and DOCCI, cross-modal alignment of unimodal models exceeds 0.3 and surpasses CLIP and SigLIP 2, but remains below Qwen3-VL-Embedding-8B and far below within-modality alignment near 0.5.
rigor: empirical
provenance: published
source: "[[herbst2026where]]"
locator: "Section 3.3, Figure 5"
assumes: ["[[DOCCI image-caption pairs]]"]
shows: ["[[Representational similarity]]"]
architectures: ["[[Transformers]]"]
unreported: [target, objective, initialization, algorithm, regime]
about: ["[[Platonic representation hypothesis]]"]
review: draft
---

On [[COCO]] and [[DOCCI image-caption pairs|DOCCI]], the mutual $k$-nearest-neighbour cross-modal alignment of unimodal vision and language models reaches a score above $0.3$, surpassing explicitly aligned vision-language models such as CLIP and SigLIP 2 but remaining below Qwen3-VL-Embedding-8B. It remains far below the score of about $0.5$ observed for models of the same modality, so unimodal vision and language models learn partially shared representations that support cross-modal neighbourhood agreement but are substantially less similar than models operating on one modality. Shortening the DOCCI captions reduces absolute cross-modal alignment while leaving the relative ordering of model pairs largely unchanged.

```quote
As displayed in Figure 5, the cross-modal alignment of unimodal models on COCO and DOCCI reaches a mutual $k$-NN score above 0.3, surpassing VLMs such as CLIP and SigLIP 2, but remaining below Qwen3-VL-Embedding-8B. [...] This shows that strong downstream retrieval performance is compatible with high cross-modal neighborhood agreement. The cross-modal alignment of unimodal models remains far below a mutual $k$-NN score of 0.5 observed for models of the same modality. [...] Shortening the captions reduces absolute cross-modal alignment, but leaves the relative ordering of the model pairs largely unchanged.
```

## Method

The source compares four regimes on COCO and DOCCI: randomly initialized models, unimodal vision-language model pairs, explicitly aligned vision-language models (CLIP ViT-L/14, SigLIP 2 So400m and Qwen3-VL-Embedding-8B, using their final shared image-text embeddings; for context-length overflows the text is split and averaged), and pairs of unimodal models within one modality. Alignment is mutual $k$-nearest-neighbour overlap with $k=10$ on 1,024 image-caption pairs. The DOCCI caption variants keep the images fixed while shortening captions to 10%, 25%, 50% or 75% of their original length.

## Remarks

- This measurement limits how much agreement the conjecture's convergence picture reaches so far: cross-modal alignment is partial and remains far below same-modality alignment, which the source reports as context rather than as a refutation ([[herbst2026where]], Section 3.3). No `supports` or `contradicts` relation is recorded.
- The evaluated models, datasets and metric limit the conclusions; mutual $k$-NN is one notion of alignment and absolute scores depend on its hyperparameters and on representation extraction ([[herbst2026where]], Section 4).
- The training objectives, targets, initialization, algorithms and scale regimes of the model suite are not reported in a form that fixes conditions here, so those parts are listed as unreported.
