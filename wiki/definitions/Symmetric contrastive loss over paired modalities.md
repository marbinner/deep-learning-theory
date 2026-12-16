---
type: definition
kind: object
axis: objective
summary: "The average of the first-to-second and second-to-first cross-entropy losses over the cosine similarities of the embeddings of a batch of paired examples, scaled by a temperature."
source: "[[liang2022mind]]"
locator: "Section 4.1"
review: draft
---

Given a batch of $B$ paired examples, let $a_i$ be the L2-normalized embedding of the $i$-th input from the first modality, $c_i$ that of the $i$-th input from the second modality, and $\tau > 0$ a temperature. The **symmetric contrastive loss over paired modalities** is the average of the first-to-second and second-to-first cross-entropy losses over the cosine similarities of the embeddings in the batch:

$$\mathcal{L}_{\mathrm{contrast}} = -\frac{1}{2B}\sum_{i=1}^{B}\left(\log\frac{\exp(a_i^\top c_i/\tau)}{\sum_{j=1}^{B}\exp(a_i^\top c_j/\tau)} + \log\frac{\exp(a_i^\top c_i/\tau)}{\sum_{j=1}^{B}\exp(a_j^\top c_i/\tau)}\right).$$

It pulls the embeddings of each matched pair together and pushes each embedding away from the unpaired embeddings of the other modality in the batch.

```quote
Given a batch of $N$ (image, text) pairs, CLIP learns to predict which of the $N\times N$ possible (image, text) pairs are aligned.
In other words, CLIP learns to maximize the cosine similarity of the image and text embeddings of the $N$ real pairs in the batch while minimizing the cosine similarity of the embeddings of the $N^{2}-N$ incorrect pairs.
Formally, the optimization objective is the average of two losses: one for image-to-text classification:

$$\small\mathcal{L}_{\mathcal{I}\rightarrow\mathcal{T}}=-\frac{1}{N}\sum_{i=1}^{N}\log\frac{\exp(\mathbf{x}_{i}\cdot\mathbf{y}_{i}/\tau)}{\sum_{j=1}^{N}\exp(\mathbf{x}_{i}\cdot\mathbf{y}_{j}/\tau)}$$

and the other for text-to-image classification:

$$\small\mathcal{L}_{\mathcal{T}\rightarrow\mathcal{I}}=-\frac{1}{N}\sum_{i=1}^{N}\log\frac{\exp(\mathbf{x}_{i}\cdot\mathbf{y}_{i}/\tau)}{\sum_{j=1}^{N}\exp(\mathbf{x}_{j}\cdot\mathbf{y}_{i}/\tau)}$$

Here, $\mathbf{x}_{i}$ and $\mathbf{y}_{j}$ are the L2-normalized embedding of image in the $i$-th pair and that of text in the $j$-th pair, respectively. $\tau$ is a learned temperature parameter to scale the logits.
```

> [!notation]
> - $\mathcal{L}_{\mathrm{contrast}}$ — the symmetric contrastive loss of a batch.
> - $a_i$ — the L2-normalized embedding of the $i$-th input from the first modality.
> - $c_j$ — the L2-normalized embedding of the $j$-th input from the second modality.
> - $\tau$ — the temperature that divides the cosine similarities before the softmax.

## Remarks

- The source writes the batch size as `N`, the image embedding as `x_i`, the text embedding as `y_i` and the two loss terms as `\mathcal{L}_{\mathcal{I}\rightarrow\mathcal{T}}` and `\mathcal{L}_{\mathcal{T}\rightarrow\mathcal{I}}`; this wiki writes the batch size as $B$, the embeddings as $a_i$ and $c_j$, and their average as $\mathcal{L}_{\mathrm{contrast}}$.
- In CLIP, the temperature is learned and the final learned temperature of the source is $\tau = 1/100$ (Section 4.1).
- This is the objective of CLIP that the source uses to study the modality gap; it is not the pairwise margin contrastive loss of [[Contrastive loss]].
