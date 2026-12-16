---
type: result
summary: "Training CLIP from scratch on MSCOCO Caption leaves a gap of 1.2991 from random initialization and 0.7457 when the text embeddings are orthogonally aligned to the image embeddings at initialization."
rigor: empirical
provenance: published
source: "[[liang2022mind]]"
locator: "Section 4.4"
assumes: ["[[MSCOCO]]", "[[Two-encoder multimodal model]]", "[[Symmetric contrastive loss over paired modalities]]", "[[Randomly initialized weights]]"]
unreported: [algorithm, regime]
uses: ["[[Modality gap (definition)]]"]
shows: ["[[Modality gap]]"]
review: draft
architectures: ["[[Transformers]]"]
---

Two CLIP models are trained from scratch on the [[MSCOCO|MSCOCO Caption]] training set with the [[Symmetric contrastive loss over paired modalities|symmetric contrastive loss]] at batch size 64 and temperature $\tau = 1/100$, using three random seeds. The model with [[Randomly initialized weights|random initialization]] has an initial gap distance of $1.1891 \pm 0.0017$ and ends at $1.2991 \pm 0.0389$. The model whose text embeddings are transformed at initialization by an orthogonal matrix to align with the image embeddings has an initial gap distance of $0.0388 \pm 0.0351$ and ends at $0.7457 \pm 0.0633$. The source reads the comparison as showing that the final modality gap is caused by both initialization and optimization.

```quote
To explore how the final modality gap is affected by a combination of both factors, we train two CLIP models from scratch: one model uses random initialization, where the gap is large $\|\vec{\Delta}_{\text{gap}}\|=1.1891\pm 0.0017$ because of the cone effect discuss in Sec. 2; another model amends the gap at the initialization by transforming text embeddings to be close to the image embeddings, where the gap is almost zero $\|\vec{\Delta}_{\text{gap}}\|=0.0388\pm 0.0351$. [...] We train both models on the MSCOCO Caption training set with batch size 64 and temperature $\tau=\frac{1}{100}$ (i.e., CLIP’s learned temperature). After training, the original model gap changes from $1.1891\pm 0.0017$ to $1.2991\pm 0.0389$, while the amended model gap changes from $0.0388\pm 0.0351$ to $0.7457\pm 0.0633$. Numbers are 95% confidence interval over three runs with different random seeds.
```

## Method

Two CLIP models are trained from scratch on the MSCOCO Caption training set with batch size 64 and temperature $\tau = 1/100$. For the amended model, the source amends the gap at initialization by applying an orthogonal matrix to the text embeddings, with the matrix chosen to minimize the distance between the image embeddings and the transformed text embeddings, and computes the contrastive loss on the image embeddings and the transformed text embeddings. The reported numbers are means with 95% confidence intervals over three runs with different random seeds (Section 4.4). The source says the gap after ablating the initialization gap is 57% of that of the model without amending the gap (Section 4.4).

## Remarks

- The source amends the gap at initialization by applying an orthogonal transform to the text embeddings; during training the loss still encourages a gap, and the amended model ends with a gap distance about 57% of the unamended model's.
- The source reports the gap distance at initialization and after training, with 95% confidence intervals over three runs; the optimizer and number of training steps are not reported in the text.
- The result is an empirical comparison of two initialization conditions, not a theorem that decomposes the final gap into additive contributions.
