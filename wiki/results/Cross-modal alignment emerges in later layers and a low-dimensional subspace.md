---
type: result
summary: On WIT image-caption pairs, cross-modal alignment between unimodal vision and language models emerges mainly in later layers and is largely captured in about 100 dimensions.
rigor: empirical
provenance: published
source: "[[herbst2026where]]"
locator: "Section 3.1, Figures 1 and 2"
assumes: ["[[WIT image-caption pairs]]"]
shows: ["[[Representational similarity]]"]
architectures: ["[[Transformers]]"]
unreported: [objective, target, initialization, algorithm, regime]
about: ["[[Platonic representation hypothesis]]"]
review: draft
---

On [[WIT image-caption pairs|WIT]] image-caption pairs, the mutual $k$-nearest-neighbour alignment between unimodal vision and language models emerges mainly in later layers and peaks at a score of $0.143$ between DINOv3 layer 21 and Qwen3-8B layer 30. Final-layer representations do not always attain the maximum, and within-modality alignment is much stronger: vision models form three broad block-diagonal regions above $0.3$ and peak at $0.538$ among later layers, while language models reach about $0.5$. Compressing each layer through PCA shows that retaining $40\%$ of the variance preserves or slightly improves alignment for most models, and the cross-modal alignment is largely captured within a subspace of approximately $100$ dimensions rather than the original $1{,}536$ to $5{,}120$ language-space dimensions.

```quote
Cross-modal alignment emerges mainly in later layers, once more abstract semantic representations have formed, and peaks at a mutual $k$-NN score of $0.143$ between DINOv3 layer 21 and Qwen3-8B layer 30. Within-modality alignment is much stronger. Vision models form three broad block-diagonal regions above $0.3$, peaking at $0.538$ among later layers. [...] Figure 2 shows that retaining 40% of the variance preserves or slightly improves alignment for most models, suggesting that lower-variance directions mainly capture modality-specific or noisy information. [...] In particular, the results suggest that the cross-modal alignment is largely captured within a relatively small subspace of approximately 100 dimensions, compared to the original language spaces with 1,536–5,120 dimensions.
```

## Method

The source compares unimodal vision models (DINOv2 ViT-L, DINOv3 ViT-L and MAE ViT-L) with 21 generative language models from the BLOOMZ, Llama, Mistral, Qwen, Gemma and DeepSeek families plus the text-embedding models Qwen3-Embedding-8B and NV-Embed-v2, on image-caption pairs with 1,024 samples and mutual $k$-nearest-neighbour overlap with $k=10$. Features are the CLS token for vision models and mean-pooled token representations for language models, L2-normalized. For the layer analysis, alignment is computed for every pair of layers on WIT. For the subspace analysis, PCA is fit independently for each layer of each model on the representation, with separate transformations for language and vision; the source reports alignment against the number of retained principal components and the fraction of variance retained.

## Remarks

- The source limits its conclusions to the evaluated models, datasets and alignment metrics; mutual $k$-NN captures one notion of alignment and its absolute score depends on the hyperparameters, representation extraction and evaluation data ([[herbst2026where]], Section 4).
- The experiment reports alignment between unimodal models on WIT; the training objectives, targets, initialization, algorithms and scale regimes of the model suite are not reported in a form that fixes conditions here, so those parts are listed as unreported.
