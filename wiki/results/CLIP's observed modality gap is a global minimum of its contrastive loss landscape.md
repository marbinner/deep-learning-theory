---
type: result
summary: "On 5,000 MSCOCO Caption validation pairs, CLIP's observed gap distance of 0.82 is a global minimum of its contrastive loss at temperature 1/100, and the repulsive structure disappears at higher temperatures."
rigor: empirical
provenance: published
source: "[[liang2022mind]]"
locator: "Section 4.2 and Figure 3(b-d)"
assumes: ["[[MSCOCO]]", "[[Two-encoder multimodal model]]", "[[Symmetric contrastive loss over paired modalities]]"]
unreported: [initialization, algorithm]
uses: ["[[Modality gap (definition)]]"]
explains: ["[[Modality gap]]"]
review: draft
architectures: ["[[Transformers]]"]
---

On 5,000 image-caption validation pairs of [[MSCOCO]], the embeddings of CLIP have a [[Modality gap (definition)|modality gap]] of distance $0.82$. When the embeddings are shifted towards closing the gap (or past it to the other side), the [[Symmetric contrastive loss over paired modalities|symmetric contrastive loss]] at temperature $\tau = 1/100$ is smallest at the observed gap and rises as the gap is closed, with a local minimum at the opposite "back-to-back" position. When the temperature increases, the repulsive structure and the local minimum gradually disappear and closing the gap becomes more optimal.

```quote
Figure 3(b) shows the contrastive loss landscape on different amount of modality gap under temperature $\tau=\frac{1}{100}$ (i.e., CLIP’s learned final temperature). We found that the default gap distance $\|\vec{\Delta}_{\text{gap}}\|=0.82$ actually achieves the global minimum, and shifting toward closing the gap increases the contrastive loss.
Interestingly, there is a local minimum when we shift the text embeddings to the opposite side in a “back-to-back position.”
Together, these results show that there is a repulsive structure in the contrastive loss landscape that preserves the modality gap. However, when the temperature increases (Figure 3(c,d)), the repulsive structure and the local minimum gradually disappear, and closing the gap becomes more optimal. This indicates that the repulsive structure and the optimal gap are temperature-dependent.
```

## Method

For 5,000 image-caption pairs from the validation set of MSCOCO Caption, the source computes the gap vector $\Delta_{\mathrm{gap}}$ of the L2-normalized image and text embeddings of CLIP, whose norm is $0.82$. It shifts every image embedding by $-\lambda \Delta_{\mathrm{gap}}$ and every text embedding by $+\lambda \Delta_{\mathrm{gap}}$ for a scalar shift $\lambda$, re-normalizes each shifted embedding to the unit sphere, measures the remaining gap distance between the two shifted centers, and evaluates the contrastive loss on the shifted embedding pairs at temperatures $\tau = 1/100$ and higher (Figure 3(a-d)). The source says the evaluation of CLIP uses batch size 50 (footnote 4).

## Remarks

- The experiment shifts the embeddings by hand and re-normalizes them; it does not train a model, so it measures the contrastive loss on shifted embeddings rather than the outcome of optimization.
- The source also fine-tunes CLIP at six temperatures on MSCOCO Caption training and reports that the gap decreases monotonically with increasing temperature (Section 4.2 and Supplementary Figure 8); that separate experiment has no statement on this page.
- The source defines the gap distance as the norm of the difference of the two centers and notes that in CLIP the embeddings are L2-normalized and lie on the unit sphere.
