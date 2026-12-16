---
type: definition
kind: object
family: loss
summary: "The symmetric cross-entropy loss that trains an image encoder and a text encoder to score the matched pairs of a batch above all mismatched pairs, using a temperature on the cosine similarities."
axis: objective
source: "[[radford2021learning]]"
locator: "Section 2.3"
task: contrastive
proper-scoring-rule:
review: draft
---

The **image-text contrastive loss** is the symmetric cross-entropy loss over the cosine similarities of the image and text embeddings of a batch of $N$ image–text pairs. Let the image encoder map the $i$-th image to an $\ell_2$-normalized embedding $u_i \in \mathbb{R}^\kappa$ and the text encoder map the $i$-th text to an $\ell_2$-normalized embedding $v_i \in \mathbb{R}^\kappa$, and let $\tau > 0$ be the temperature. The loss is the average of the image-to-text and text-to-image softmax cross-entropies,

$$\ell_{\mathrm{ITC}} = \frac{1}{2}\Bigl(\ell_{\mathrm{i2t}} + \ell_{\mathrm{t2i}}\Bigr),$$

$$\ell_{\mathrm{i2t}} = -\frac{1}{N}\sum_{i=1}^{N}\log\frac{\exp(u_i^\top v_i / \tau)}{\sum_{j=1}^{N}\exp(u_i^\top v_j / \tau)}, \qquad \ell_{\mathrm{t2i}} = -\frac{1}{N}\sum_{i=1}^{N}\log\frac{\exp(u_i^\top v_i / \tau)}{\sum_{j=1}^{N}\exp(u_j^\top v_i / \tau)} .$$

The numerator of each term is the similarity of the matched pair $(i, i)$, and the denominator compares it with the $N-1$ mismatched texts for image $i$ in the first term and the $N-1$ mismatched images for text $i$ in the second. The loss is smallest when each matched pair has the largest similarity in its row and column of the $N \times N$ similarity matrix.

> [!notation]
> - $\ell_{\mathrm{ITC}}$ — the image-text contrastive loss of the batch.
> - $\ell_{\mathrm{i2t}}$ — the image-to-text cross-entropy term of the loss.
> - $\ell_{\mathrm{t2i}}$ — the text-to-image cross-entropy term of the loss.
> - $N$ — the number of image–text pairs in the batch.
> - $u_i$ — the $\ell_2$-normalized embedding of the image of the $i$-th pair, in $\mathbb{R}^\kappa$.
> - $v_i$ — the $\ell_2$-normalized embedding of the text of the $i$-th pair, in $\mathbb{R}^\kappa$.
> - $\tau$ — the temperature of the image-text contrastive model, which scales the cosine similarities.
> - $\kappa$ — the dimension of the shared embedding space.

```quote
Given a batch of $N$ (image, text) pairs, CLIP is trained to predict which of the $N\times N$ possible (image, text) pairings across a batch actually occurred. To do this, CLIP learns a multi-modal embedding space by jointly training an image encoder and text encoder to maximize the cosine similarity of the image and text embeddings of the $N$ real pairs in the batch while minimizing the cosine similarity of the embeddings of the $N^{2}-N$ incorrect pairings. We optimize a symmetric cross entropy loss over these similarity scores.
```

## Remarks

- The source describes the loss in words and gives its implementation as pseudocode in Figure 3; the two symmetric softmax terms above are the standard explicit form, also written by [[liang2022mind]] in Section 4.1. In CLIP the temperature $\tau$ is a learnable parameter, initialized to the equivalent of $0.07$, rather than a fixed hyperparameter (Sections 2.3 and 2.5).
- The batch construction is the multi-class $N$-pair loss of Sohn (2016), popularized as the [[InfoNCE loss]] (Section 2.3). Unlike the pairwise [[Sigmoid contrastive loss]], every pair in the batch is normalized against all other pairs in its row and column.
- The source does not discuss the expectation of the loss as a scoring rule, so `proper-scoring-rule` is left empty. The loss uses cosine similarity of $\ell_2$-normalized embeddings and learns a separate linear projection from each encoder to the shared space (Section 2.3).
- The loss makes a wrong pairing more costly when $\tau$ is small: dividing the similarities by a smaller temperature sharpens the softmax and puts more weight on the hardest mismatched pairs.
